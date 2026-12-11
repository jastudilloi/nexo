//! Comandos Tauri para explorador híbrido de archivos (local + GitHub) y lanzador de IDE.

use crate::bd::{ajustes, proyectos};
use crate::estado::EstadoLocal;
use crate::servicios::archivos_locales::{
    construir_arbol_local, leer_archivo_local_seguro, NodoArchivo, VistaPreviaArchivo,
};
use crate::servicios::github::{
    construir_arbol_github, leer_archivo_github, listar_repos_usuario, RepoGithub,
};
use crate::servicios::lanzador::{abrir_carpeta_local, abrir_en_ide};
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use serde::Serialize;
use std::path::Path;
use tauri::State;

/// Respuesta del árbol de archivos indicando el origen activo (`local` o `github`).
#[derive(Debug, Clone, Serialize)]
pub struct RespuestaArbolArchivos {
    pub fuente: Option<String>,
    pub arbol: Vec<NodoArchivo>,
}

/// Respuesta al consultar la lista de repositorios de GitHub del usuario.
#[derive(Debug, Clone, Serialize)]
pub struct RespuestaReposGithub {
    pub configurado: bool,
    pub repos: Vec<RepoGithub>,
}

#[tauri::command]
pub async fn obtener_arbol_archivos(
    estado: State<'_, EstadoLocal>,
    proyecto_id: i64,
    fuente: Option<String>,
) -> ResultadoDominio<RespuestaArbolArchivos> {
    let proyecto = proyectos::obtener_proyecto(&estado.bd, proyecto_id)
        .await?
        .ok_or_else(|| ErrorDominio::NoEncontrado("Proyecto no encontrado.".into()))?;

    let tiene_local = !proyecto.ruta_local.trim().is_empty();
    let tiene_github = !proyecto.repositorio_github.trim().is_empty();
    let solicitada = fuente.unwrap_or_else(|| "auto".into());

    let activa = match solicitada.as_str() {
        "local" => Some("local"),
        "github" => Some("github"),
        _ => {
            if tiene_local {
                Some("local")
            } else if tiene_github {
                Some("github")
            } else {
                None
            }
        }
    };

    match activa {
        None => Ok(RespuestaArbolArchivos {
            fuente: None,
            arbol: Vec::new(),
        }),
        Some("local") => {
            if !tiene_local {
                return Ok(RespuestaArbolArchivos {
                    fuente: Some("local".into()),
                    arbol: Vec::new(),
                });
            }
            let arbol = construir_arbol_local(Path::new(proyecto.ruta_local.trim()))?;
            Ok(RespuestaArbolArchivos {
                fuente: Some("local".into()),
                arbol,
            })
        }
        Some(_) => {
            if !tiene_github {
                return Ok(RespuestaArbolArchivos {
                    fuente: Some("github".into()),
                    arbol: Vec::new(),
                });
            }
            let token = ajustes::obtener_token_github(&estado.bd).await?;
            let arbol = construir_arbol_github(
                &estado.http,
                token.as_deref(),
                &proyecto.repositorio_github,
            )
            .await?;
            Ok(RespuestaArbolArchivos {
                fuente: Some("github".into()),
                arbol,
            })
        }
    }
}

#[tauri::command]
pub async fn leer_archivo_proyecto(
    estado: State<'_, EstadoLocal>,
    proyecto_id: i64,
    ruta_relativa: String,
    fuente: String,
) -> ResultadoDominio<VistaPreviaArchivo> {
    let proyecto = proyectos::obtener_proyecto(&estado.bd, proyecto_id)
        .await?
        .ok_or_else(|| ErrorDominio::NoEncontrado("Proyecto no encontrado.".into()))?;

    if fuente == "github" {
        let token = ajustes::obtener_token_github(&estado.bd).await?;
        leer_archivo_github(
            &estado.http,
            token.as_deref(),
            &proyecto.repositorio_github,
            &ruta_relativa,
        )
        .await
    } else {
        leer_archivo_local_seguro(Path::new(proyecto.ruta_local.trim()), &ruta_relativa)
    }
}

#[tauri::command]
pub async fn listar_repos_github(
    estado: State<'_, EstadoLocal>,
) -> ResultadoDominio<RespuestaReposGithub> {
    let token = ajustes::obtener_token_github(&estado.bd).await?;
    let configurado = token.is_some();
    let repos = listar_repos_usuario(&estado.http, token.as_deref()).await?;
    Ok(RespuestaReposGithub { configurado, repos })
}

#[tauri::command]
pub async fn abrir_proyecto_local(
    estado: State<'_, EstadoLocal>,
    proyecto_id: i64,
    destino: String,
) -> ResultadoDominio<()> {
    let proyecto = proyectos::obtener_proyecto(&estado.bd, proyecto_id)
        .await?
        .ok_or_else(|| ErrorDominio::NoEncontrado("Proyecto no encontrado.".into()))?;

    let ruta = Path::new(proyecto.ruta_local.trim());
    if destino == "carpeta" {
        abrir_carpeta_local(ruta)
    } else {
        let comando_ide = ajustes::obtener_comando_ide(&estado.bd).await?;
        abrir_en_ide(&comando_ide, ruta)
    }
}
