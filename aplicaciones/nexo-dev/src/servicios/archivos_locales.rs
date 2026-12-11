//! Exploración segura de carpetas locales y lectura de archivos con protección anti path-traversal.

use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fs;
use std::path::{Component, Path};

/// Carpetas y archivos ignorados al recorrer proyectos locales o remotos.
pub const IGNORADOS: &[&str] = &[
    "node_modules",
    ".git",
    "target",
    "dist",
    "build",
    "vendor",
    ".next",
    ".vite",
    ".cache",
    "coverage",
    "__pycache__",
    ".venv",
    "venv",
    ".DS_Store",
];

/// Límite máximo de tamaño para previsualizar código fuente (512 KiB).
pub const MAX_TAMANO_LECTURA: u64 = 512 * 1024;
const MAX_PROFUNDIDAD: usize = 6;

/// Nodo del árbol de archivos de un proyecto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodoArchivo {
    pub nombre: String,
    pub ruta: String,
    pub tipo: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hijos: Option<Vec<NodoArchivo>>,
}

/// Respuesta de lectura segura de un archivo de texto o aviso si es binario/grande.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VistaPreviaArchivo {
    pub ruta: String,
    pub tamano: u64,
    pub demasiado_grande: bool,
    pub binario: bool,
    pub contenido: String,
}

/// Verifica si un nombre de carpeta o archivo debe omitirse.
pub fn debe_ignorarse(nombre: &str) -> bool {
    IGNORADOS.contains(&nombre)
}

/// Ordena una lista de nodos de árbol (carpetas primero, luego alfabético).
pub fn ordenar_arbol(nodos: &mut [NodoArchivo]) {
    nodos.sort_by(|a, b| match (a.tipo.as_str(), b.tipo.as_str()) {
        ("carpeta", t) if t != "carpeta" => Ordering::Less,
        (t, "carpeta") if t != "carpeta" => Ordering::Greater,
        _ => a.nombre.to_lowercase().cmp(&b.nombre.to_lowercase()),
    });

    for nodo in nodos {
        if let Some(hijos) = nodo.hijos.as_mut() {
            ordenar_arbol(hijos);
        }
    }
}

/// Construye el árbol de archivos local hasta profundidad máxima 6.
pub fn construir_arbol_local(ruta_raiz: &Path) -> ResultadoDominio<Vec<NodoArchivo>> {
    if !ruta_raiz.exists() || !ruta_raiz.is_dir() {
        return Err(ErrorDominio::NoEncontrado(format!(
            "La carpeta local no existe: {}",
            ruta_raiz.display()
        )));
    }
    construir_nivel(ruta_raiz, ruta_raiz, 0)
}

fn construir_nivel(
    raiz: &Path,
    actual: &Path,
    profundidad: usize,
) -> ResultadoDominio<Vec<NodoArchivo>> {
    if profundidad > MAX_PROFUNDIDAD {
        return Ok(Vec::new());
    }

    let entradas = fs::read_dir(actual).map_err(|e| {
        ErrorDominio::Interno(format!(
            "No se pudo leer la carpeta {}: {e}",
            actual.display()
        ))
    })?;

    let mut nodos = Vec::new();
    for entrada in entradas.flatten() {
        let nombre_os = entrada.file_name();
        let Some(nombre) = nombre_os.to_str() else {
            continue;
        };
        if debe_ignorarse(nombre) {
            continue;
        }

        let ruta_completa = entrada.path();
        let Ok(relativa) = ruta_completa.strip_prefix(raiz) else {
            continue;
        };
        let ruta_rel = relativa.to_string_lossy().replace('\\', "/");

        let Ok(tipo_archivo) = entrada.file_type() else {
            continue;
        };

        if tipo_archivo.is_dir() {
            let hijos = construir_nivel(raiz, &ruta_completa, profundidad + 1)?;
            nodos.push(NodoArchivo {
                nombre: nombre.to_string(),
                ruta: ruta_rel,
                tipo: "carpeta".into(),
                hijos: Some(hijos),
            });
        } else if tipo_archivo.is_file() {
            nodos.push(NodoArchivo {
                nombre: nombre.to_string(),
                ruta: ruta_rel,
                tipo: "archivo".into(),
                hijos: None,
            });
        }
    }

    ordenar_arbol(&mut nodos);
    Ok(nodos)
}

/// Lee un archivo dentro de `ruta_raiz` bloqueando cualquier intento de salir de la carpeta.
pub fn leer_archivo_local_seguro(
    ruta_raiz: &Path,
    ruta_relativa: &str,
) -> ResultadoDominio<VistaPreviaArchivo> {
    let rel_limpia = ruta_relativa.trim();
    if rel_limpia.is_empty() {
        return Err(ErrorDominio::Validacion(
            "Falta la ruta del archivo.".into(),
        ));
    }

    let rel_path = Path::new(rel_limpia);
    if rel_path.is_absolute()
        || rel_path
            .components()
            .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
    {
        return Err(ErrorDominio::Prohibido(
            "Acceso denegado fuera de la carpeta del proyecto.".into(),
        ));
    }

    let raiz_canon = fs::canonicalize(ruta_raiz).map_err(|_| {
        ErrorDominio::NoEncontrado("La carpeta local del proyecto no existe.".into())
    })?;
    let destino_sin_canon = raiz_canon.join(rel_path);
    let destino_canon = fs::canonicalize(&destino_sin_canon)
        .map_err(|_| ErrorDominio::NoEncontrado("El archivo solicitado no existe.".into()))?;

    if !destino_canon.starts_with(&raiz_canon) {
        return Err(ErrorDominio::Prohibido(
            "Acceso denegado fuera de la carpeta del proyecto.".into(),
        ));
    }

    let meta = fs::metadata(&destino_canon)
        .map_err(|e| ErrorDominio::Interno(format!("Error al inspeccionar archivo: {e}")))?;
    if !meta.is_file() {
        return Err(ErrorDominio::Validacion(
            "La ruta indicada no corresponde a un archivo.".into(),
        ));
    }

    let tamano = meta.len();
    if tamano > MAX_TAMANO_LECTURA {
        return Ok(VistaPreviaArchivo {
            ruta: rel_limpia.replace('\\', "/"),
            tamano,
            demasiado_grande: true,
            binario: false,
            contenido: String::new(),
        });
    }

    let bytes = fs::read(&destino_canon)
        .map_err(|e| ErrorDominio::Interno(format!("No se pudo leer el archivo: {e}")))?;

    let muestra = &bytes[..bytes.len().min(8000)];
    if muestra.contains(&0) {
        return Ok(VistaPreviaArchivo {
            ruta: rel_limpia.replace('\\', "/"),
            tamano,
            demasiado_grande: false,
            binario: true,
            contenido: String::new(),
        });
    }

    Ok(VistaPreviaArchivo {
        ruta: rel_limpia.replace('\\', "/"),
        tamano,
        demasiado_grande: false,
        binario: false,
        contenido: String::from_utf8_lossy(&bytes).into_owned(),
    })
}
