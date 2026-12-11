//! Integración con la API REST de GitHub (repositorios, código, commits e Issues).

use crate::servicios::archivos_locales::{
    debe_ignorarse, ordenar_arbol, NodoArchivo, VistaPreviaArchivo, MAX_TAMANO_LECTURA,
};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use nexo_compartido::release::InfoCommit;
use reqwest::header::{ACCEPT, AUTHORIZATION, USER_AGENT};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const GH_API: &str = "https://api.github.com";

/// Repositorio de GitHub retornado al listar la cuenta del usuario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoGithub {
    pub nombre_completo: String,
    pub privado: bool,
    pub rama_por_defecto: String,
}

/// Referencia del Issue creado en GitHub desde un ticket de oficina.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IssueGithubCreado {
    pub numero: i64,
    pub url: String,
}

#[derive(Debug, Deserialize)]
struct RespuestaRepoGh {
    full_name: String,
    private: bool,
    default_branch: String,
}

#[derive(Debug, Deserialize)]
struct RespuestaArbolGh {
    tree: Vec<ElementoArbolGh>,
}

#[derive(Debug, Deserialize)]
struct ElementoArbolGh {
    path: String,
    #[serde(rename = "type")]
    tipo: String,
}

#[derive(Debug, Deserialize)]
struct RespuestaArchivoGh {
    size: u64,
    content: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RespuestaCommitGh {
    sha: String,
    commit: DetalleCommitGh,
}

#[derive(Debug, Deserialize)]
struct DetalleCommitGh {
    message: String,
    author: Option<AutorCommitGh>,
}

#[derive(Debug, Deserialize)]
struct AutorCommitGh {
    name: Option<String>,
    date: Option<String>,
}

#[derive(Debug, Serialize)]
struct SolicitudIssueGh {
    title: String,
    body: String,
    labels: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct RespuestaIssueGh {
    number: i64,
    html_url: String,
}

fn construir_peticion(
    http: &Client,
    metodo: reqwest::Method,
    url: &str,
    token: Option<&str>,
) -> reqwest::RequestBuilder {
    let mut req = http
        .request(metodo, url)
        .header(ACCEPT, "application/vnd.github+json")
        .header(USER_AGENT, "Nexo-Desktop-App");

    if let Some(t) = token.map(str::trim).filter(|s| !s.is_empty()) {
        req = req.header(AUTHORIZATION, format!("Bearer {t}"));
    }
    req
}

/// Lista hasta 100 repositorios accesibles por el `GITHUB_TOKEN` local del usuario.
pub async fn listar_repos_usuario(
    http: &Client,
    token: Option<&str>,
) -> ResultadoDominio<Vec<RepoGithub>> {
    let Some(tok) = token.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(Vec::new());
    };

    let url = format!("{GH_API}/user/repos?sort=updated&per_page=100");
    let resp = construir_peticion(http, reqwest::Method::GET, &url, Some(tok))
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("No se pudo contactar a GitHub: {e}")))?;

    if !resp.status().is_success() {
        return Err(ErrorDominio::Externo(format!(
            "GitHub respondió con estado {} al listar repositorios. Verifica tu token.",
            resp.status()
        )));
    }

    let lista: Vec<RespuestaRepoGh> = resp
        .json()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Respuesta inesperada de GitHub: {e}")))?;

    Ok(lista
        .into_iter()
        .map(|r| RepoGithub {
            nombre_completo: r.full_name,
            privado: r.private,
            rama_por_defecto: r.default_branch,
        })
        .collect())
}

/// Construye el árbol de archivos remoto desde GitHub API sin clonar el repositorio.
pub async fn construir_arbol_github(
    http: &Client,
    token: Option<&str>,
    repo_completo: &str,
) -> ResultadoDominio<Vec<NodoArchivo>> {
    let repo = repo_completo.trim();
    if repo.is_empty() {
        return Ok(Vec::new());
    }

    let resp_repo = construir_peticion(
        http,
        reqwest::Method::GET,
        &format!("{GH_API}/repos/{repo}"),
        token,
    )
    .send()
    .await
    .map_err(|e| ErrorDominio::Externo(format!("Error al consultar repo '{repo}': {e}")))?;

    if !resp_repo.status().is_success() {
        return Err(ErrorDominio::Externo(format!(
            "No se pudo acceder al repositorio '{repo}' en GitHub ({}).",
            resp_repo.status()
        )));
    }

    let info_repo: RespuestaRepoGh = resp_repo
        .json()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Error al leer metadatos de GitHub: {e}")))?;

    let url_arbol = format!(
        "{GH_API}/repos/{repo}/git/trees/{}?recursive=1",
        info_repo.default_branch
    );
    let resp_arbol = construir_peticion(http, reqwest::Method::GET, &url_arbol, token)
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Error al leer árbol de GitHub: {e}")))?;

    if !resp_arbol.status().is_success() {
        return Err(ErrorDominio::Externo(format!(
            "Error al leer árbol de archivos en GitHub ({}).",
            resp_arbol.status()
        )));
    }

    let datos_arbol: RespuestaArbolGh = resp_arbol
        .json()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Error al decodificar árbol GitHub: {e}")))?;

    let mut raiz: Vec<NodoArchivo> = Vec::new();
    let mut mapa_indices: HashMap<String, Vec<usize>> = HashMap::new();

    for item in datos_arbol.tree {
        let partes: Vec<&str> = item.path.split('/').collect();
        if partes.iter().any(|p| debe_ignorarse(p)) {
            continue;
        }
        let nombre = partes.last().copied().unwrap_or(&item.path).to_string();
        let padre_ruta = if partes.len() > 1 {
            partes[..partes.len() - 1].join("/")
        } else {
            String::new()
        };

        let es_dir = item.tipo == "tree";
        let nodo = NodoArchivo {
            nombre,
            ruta: item.path.clone(),
            tipo: if es_dir {
                "carpeta".into()
            } else {
                "archivo".into()
            },
            hijos: if es_dir { Some(Vec::new()) } else { None },
        };

        if padre_ruta.is_empty() {
            let idx = raiz.len();
            raiz.push(nodo);
            if es_dir {
                mapa_indices.insert(item.path, vec![idx]);
            }
        } else if let Some(indices_padre) = mapa_indices.get(&padre_ruta).cloned() {
            if let Some(carpeta) = buscar_carpeta_mut(&mut raiz, &indices_padre) {
                if let Some(hijos) = carpeta.hijos.as_mut() {
                    let idx = hijos.len();
                    hijos.push(nodo);
                    if es_dir {
                        let mut nueva_ruta_idx = indices_padre;
                        nueva_ruta_idx.push(idx);
                        mapa_indices.insert(item.path, nueva_ruta_idx);
                    }
                }
            }
        }
    }

    ordenar_arbol(&mut raiz);
    Ok(raiz)
}

fn buscar_carpeta_mut<'a>(
    nodos: &'a mut [NodoArchivo],
    indices: &[usize],
) -> Option<&'a mut NodoArchivo> {
    let (&primero, resto) = indices.split_first()?;
    let mut actual = nodos.get_mut(primero)?;
    for &idx in resto {
        actual = actual.hijos.as_mut()?.get_mut(idx)?;
    }
    Some(actual)
}

/// Lee el contenido de un archivo remoto en GitHub decodificando Base64.
pub async fn leer_archivo_github(
    http: &Client,
    token: Option<&str>,
    repo_completo: &str,
    ruta_archivo: &str,
) -> ResultadoDominio<VistaPreviaArchivo> {
    let ruta_limpia = ruta_archivo.trim().trim_start_matches('/');
    let url = format!(
        "{GH_API}/repos/{}/contents/{}",
        repo_completo.trim(),
        ruta_limpia
    );

    let resp = construir_peticion(http, reqwest::Method::GET, &url, token)
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Error al leer archivo de GitHub: {e}")))?;

    if !resp.status().is_success() {
        return Err(ErrorDominio::Externo(format!(
            "No se pudo leer el archivo en GitHub ({}).",
            resp.status()
        )));
    }

    let archivo: RespuestaArchivoGh = resp
        .json()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Error al decodificar archivo GitHub: {e}")))?;

    if archivo.size > MAX_TAMANO_LECTURA {
        return Ok(VistaPreviaArchivo {
            ruta: ruta_limpia.to_string(),
            tamano: archivo.size,
            demasiado_grande: true,
            binario: false,
            contenido: String::new(),
        });
    }

    let b64_limpio: String = archivo
        .content
        .unwrap_or_default()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let bytes = BASE64
        .decode(b64_limpio)
        .map_err(|e| ErrorDominio::Externo(format!("Contenido base64 inválido de GitHub: {e}")))?;

    let muestra = &bytes[..bytes.len().min(8000)];
    if muestra.contains(&0) {
        return Ok(VistaPreviaArchivo {
            ruta: ruta_limpia.to_string(),
            tamano: archivo.size,
            demasiado_grande: false,
            binario: true,
            contenido: String::new(),
        });
    }

    Ok(VistaPreviaArchivo {
        ruta: ruta_limpia.to_string(),
        tamano: archivo.size,
        demasiado_grande: false,
        binario: false,
        contenido: String::from_utf8_lossy(&bytes).into_owned(),
    })
}

/// Obtiene los últimos commits remotos desde GitHub API.
pub async fn obtener_commits_github(
    http: &Client,
    token: Option<&str>,
    repo_completo: &str,
    limite: usize,
) -> ResultadoDominio<Vec<InfoCommit>> {
    let url = format!(
        "{GH_API}/repos/{}/commits?per_page={limite}",
        repo_completo.trim()
    );
    let resp = construir_peticion(http, reqwest::Method::GET, &url, token)
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Error al consultar commits en GitHub: {e}")))?;

    if !resp.status().is_success() {
        return Ok(Vec::new());
    }

    let lista: Vec<RespuestaCommitGh> = resp.json().await.unwrap_or_default();
    Ok(lista
        .into_iter()
        .map(|c| InfoCommit {
            hash: c.sha.chars().take(7).collect(),
            mensaje: c.commit.message.lines().next().unwrap_or("").to_string(),
            autor: c
                .commit
                .author
                .as_ref()
                .and_then(|a| a.name.clone())
                .unwrap_or_default(),
            fecha: c
                .commit
                .author
                .as_ref()
                .and_then(|a| a.date.as_deref())
                .map(|d| d.chars().take(10).collect())
                .unwrap_or_default(),
        })
        .collect())
}

/// Publica un Issue en el repositorio de GitHub asociado al proyecto en 1 clic.
pub async fn crear_issue_github(
    http: &Client,
    token: &str,
    repo_completo: &str,
    titulo: &str,
    cuerpo: &str,
    etiquetas: Vec<String>,
) -> ResultadoDominio<IssueGithubCreado> {
    let tok = token.trim();
    if tok.is_empty() {
        return Err(ErrorDominio::Validacion(
            "Configura tu token de GitHub en Ajustes para publicar Issues.".into(),
        ));
    }

    let repo = repo_completo.trim();
    if repo.is_empty() {
        return Err(ErrorDominio::Validacion(
            "El proyecto no tiene un repositorio de GitHub asociado.".into(),
        ));
    }

    let url = format!("{GH_API}/repos/{repo}/issues");
    let payload = SolicitudIssueGh {
        title: titulo.trim().to_string(),
        body: cuerpo.to_string(),
        labels: etiquetas,
    };

    let resp = construir_peticion(http, reqwest::Method::POST, &url, Some(tok))
        .json(&payload)
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("No se pudo conectar con GitHub: {e}")))?;

    let status = resp.status();
    if !status.is_success() {
        let detalle = resp.text().await.unwrap_or_default();
        return Err(ErrorDominio::Externo(format!(
            "GitHub rechazó la creación del Issue ({status}): {detalle}"
        )));
    }

    let creado: RespuestaIssueGh = resp
        .json()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Error al leer Issue creado: {e}")))?;

    Ok(IssueGithubCreado {
        numero: creado.number,
        url: creado.html_url,
    })
}
