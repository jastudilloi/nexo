//! Construcción del grafo de dependencias internas entre archivos de código fuente.

use crate::servicios::archivos_locales::debe_ignorarse;
use nexo_compartido::errores::ResultadoDominio;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{HashSet, VecDeque};
use std::fs;
use std::path::Path;
use std::sync::OnceLock;
use walkdir::WalkDir;

const EXTENSIONES_CODIGO: &[&str] = &[
    "ts", "tsx", "js", "jsx", "mjs", "cjs", "rs", "py", "php", "css", "scss", "vue", "svelte",
];

const EXTENSIONES_RESOLUCION: &[&str] = &[
    "",
    ".ts",
    ".tsx",
    ".js",
    ".jsx",
    ".rs",
    ".css",
    ".scss",
    ".php",
    ".py",
    "/index.ts",
    "/index.tsx",
    "/index.js",
    "/index.jsx",
    "/mod.rs",
];

const MAX_ARCHIVOS_GRAFO: usize = 250;
const MAX_PROFUNDIDAD_GRAFO: usize = 7;
const MAX_BYTES_ARCHIVO_GRAFO: u64 = 256 * 1024;

/// Nodo de archivo en el grafo interactivo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodoGrafo {
    pub id: String,
    pub nombre: String,
    pub grupo: String,
}

/// Arista dirigida (`origen` importa o depende de `destino`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnlaceGrafo {
    pub origen: String,
    pub destino: String,
}

/// Resultado completo del grafo de dependencias de un proyecto local.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrafoDependencias {
    pub configurado: bool,
    pub nodos: Vec<NodoGrafo>,
    pub enlaces: Vec<EnlaceGrafo>,
}

/// Analiza los archivos locales de un proyecto y construye nodos + enlaces de dependencias.
pub fn construir_grafo_dependencias(ruta_raiz: &Path) -> ResultadoDominio<GrafoDependencias> {
    if !ruta_raiz.exists() || !ruta_raiz.is_dir() {
        return Ok(GrafoDependencias::default());
    }

    let archivos = recolectar_archivos_codigo(ruta_raiz);
    let conjunto: HashSet<String> = archivos.iter().cloned().collect();

    let nodos: Vec<NodoGrafo> = archivos
        .iter()
        .map(|rel| {
            let partes: Vec<&str> = rel.split('/').collect();
            let nombre = partes.last().copied().unwrap_or(rel.as_str()).to_string();
            let grupo = if partes.len() > 1 {
                partes[0].to_string()
            } else {
                "raiz".into()
            };
            NodoGrafo {
                id: rel.clone(),
                nombre,
                grupo,
            }
        })
        .collect();

    let mut enlaces = Vec::new();
    let mut vistos = HashSet::new();

    for rel in &archivos {
        let ruta_completa = ruta_raiz.join(rel);
        let Ok(meta) = fs::metadata(&ruta_completa) else {
            continue;
        };
        if meta.len() > MAX_BYTES_ARCHIVO_GRAFO {
            continue;
        }
        let Ok(contenido) = fs::read_to_string(&ruta_completa) else {
            continue;
        };

        let es_rust = rel.ends_with(".rs");
        let dir = rel.rsplit_once('/').map(|(padre, _)| padre).unwrap_or("");

        let mut candidatos: Vec<String> = Vec::new();
        for crudo in extraer_imports_js_php_css(&contenido) {
            if crudo.starts_with('.') {
                let sin_ext_js = quitar_sufijo_esm(&crudo);
                let unido = if dir.is_empty() {
                    sin_ext_js.to_string()
                } else {
                    format!("{dir}/{sin_ext_js}")
                };
                candidatos.push(normalizar_ruta_posix(&unido));
            }
        }

        if es_rust {
            candidatos.extend(extraer_candidatos_rust(rel, dir, &contenido));
        }

        for base in candidatos {
            if base.is_empty() {
                continue;
            }
            let mut resuelto: Option<String> = None;
            for ext in EXTENSIONES_RESOLUCION {
                let prueba = format!("{base}{ext}");
                if conjunto.contains(&prueba) {
                    resuelto = Some(prueba);
                    break;
                }
            }

            if let Some(destino) = resuelto {
                if destino != *rel {
                    let clave = format!("{rel}->{destino}");
                    if vistos.insert(clave) {
                        enlaces.push(EnlaceGrafo {
                            origen: rel.clone(),
                            destino,
                        });
                    }
                }
            }
        }
    }

    Ok(GrafoDependencias {
        configurado: true,
        nodos,
        enlaces,
    })
}

fn recolectar_archivos_codigo(ruta_raiz: &Path) -> Vec<String> {
    let mut archivos = Vec::new();

    let iterador = WalkDir::new(ruta_raiz)
        .max_depth(MAX_PROFUNDIDAD_GRAFO)
        .into_iter()
        .filter_entry(|entrada| {
            if entrada.depth() == 0 {
                return true;
            }
            entrada
                .file_name()
                .to_str()
                .map(|n| !debe_ignorarse(n))
                .unwrap_or(false)
        });

    for entrada in iterador.flatten() {
        if archivos.len() >= MAX_ARCHIVOS_GRAFO {
            break;
        }
        if !entrada.file_type().is_file() {
            continue;
        }
        let Some(ext) = entrada.path().extension().and_then(|e| e.to_str()) else {
            continue;
        };
        if !EXTENSIONES_CODIGO.contains(&ext.to_ascii_lowercase().as_str()) {
            continue;
        }
        if let Ok(rel) = entrada.path().strip_prefix(ruta_raiz) {
            archivos.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }

    archivos.sort();
    archivos
}

fn extraer_imports_js_php_css(contenido: &str) -> Vec<String> {
    static REGEXES: OnceLock<[Regex; 3]> = OnceLock::new();
    let patrones = REGEXES.get_or_init(|| {
        [
            Regex::new(r#"(?:import|export)\s+(?:[\s\S]*?from\s+)?['"]([^'"]+)['"]"#).unwrap(),
            Regex::new(r#"require\(\s*['"]([^'"]+)['"]\s*\)"#).unwrap(),
            Regex::new(
                r#"(?:include|include_once|require|require_once)\s*\(?\s*['"]([^'"]+)['"]\s*\)?"#,
            )
            .unwrap(),
        ]
    });

    let mut resultados = Vec::new();
    for re in patrones {
        for cap in re.captures_iter(contenido) {
            if let Some(m) = cap.get(1) {
                resultados.push(m.as_str().to_string());
            }
        }
    }
    resultados
}

fn extraer_candidatos_rust(rel: &str, dir: &str, contenido: &str) -> Vec<String> {
    static RE_MOD: OnceLock<Regex> = OnceLock::new();
    static RE_USE_CRATE: OnceLock<Regex> = OnceLock::new();

    let re_mod =
        RE_MOD.get_or_init(|| Regex::new(r"(?m)^\s*(?:pub\s+)?mod\s+([a-zA-Z0-9_]+)\s*;").unwrap());
    let re_use =
        RE_USE_CRATE.get_or_init(|| Regex::new(r"\buse\s+crate::([a-zA-Z0-9_:]+)").unwrap());

    let mut candidatos = Vec::new();

    // Determinar carpeta del módulo actual para `mod foo;`
    let base_mod_dir = if rel.ends_with("/lib.rs")
        || rel.ends_with("/main.rs")
        || rel.ends_with("/mod.rs")
        || rel == "lib.rs"
        || rel == "main.rs"
    {
        dir.to_string()
    } else if let Some(stem) = rel.strip_suffix(".rs") {
        stem.to_string()
    } else {
        dir.to_string()
    };

    for cap in re_mod.captures_iter(contenido) {
        if let Some(m) = cap.get(1) {
            let nombre = m.as_str();
            let ruta = if base_mod_dir.is_empty() {
                nombre.to_string()
            } else {
                format!("{base_mod_dir}/{nombre}")
            };
            candidatos.push(normalizar_ruta_posix(&ruta));
        }
    }

    // Determinar prefijo de `src` si existe (ej. `servidor/src/...` -> `servidor/src`)
    let prefijo_src = rel
        .split_once("src/")
        .map(|(antes, _)| format!("{antes}src"))
        .unwrap_or_else(|| "src".into());

    for cap in re_use.captures_iter(contenido) {
        if let Some(m) = cap.get(1) {
            let segmentos: Vec<&str> = m.as_str().split("::").collect();
            if let Some(primero) = segmentos.first() {
                candidatos.push(normalizar_ruta_posix(&format!("{prefijo_src}/{primero}")));
                if segmentos.len() >= 2 {
                    candidatos.push(normalizar_ruta_posix(&format!(
                        "{prefijo_src}/{}/{}",
                        primero, segmentos[1]
                    )));
                }
            }
        }
    }

    candidatos
}

fn quitar_sufijo_esm(ruta: &str) -> &str {
    for sufijo in [".js", ".jsx", ".mjs", ".cjs"] {
        if let Some(base) = ruta.strip_suffix(sufijo) {
            return base;
        }
    }
    ruta
}

fn normalizar_ruta_posix(ruta: &str) -> String {
    let mut pila: VecDeque<&str> = VecDeque::new();
    for seg in ruta.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                pila.pop_back();
            }
            otro => pila.push_back(otro),
        }
    }
    pila.into_iter().collect::<Vec<_>>().join("/")
}
