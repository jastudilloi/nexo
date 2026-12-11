//! Comandos Tauri para historial Git (local/GitHub), estado y publicación de releases.

use crate::bd::{ajustes, proyectos, releases};
use crate::estado::EstadoLocal;
use crate::servicios::{cliente_vps, git_local, github};
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use nexo_compartido::release::{
    CrearReleaseDto, EstadoGit, InfoCommit, Release, ResultadoCommitGit,
};
use serde::Serialize;
use std::path::Path;
use tauri::State;

/// Lista de commits junto con el origen desde donde se obtuvieron (`local` o `github`).
#[derive(Debug, Clone, Serialize)]
pub struct RespuestaCommitsProyecto {
    pub fuente: Option<String>,
    pub commits: Vec<InfoCommit>,
}

/// Release creada acompañada del resultado opcional de commit/push en Git local.
#[derive(Debug, Clone, Serialize)]
pub struct RespuestaCrearRelease {
    #[serde(flatten)]
    pub release: Release,
    pub resultado_git: Option<ResultadoCommitGit>,
}

#[tauri::command]
pub async fn obtener_commits_proyecto(
    estado: State<'_, EstadoLocal>,
    proyecto_id: i64,
) -> ResultadoDominio<RespuestaCommitsProyecto> {
    let proyecto = proyectos::obtener_proyecto(&estado.bd, proyecto_id)
        .await?
        .ok_or_else(|| ErrorDominio::NoEncontrado("Proyecto no encontrado.".into()))?;

    let ruta_local = proyecto.ruta_local.trim();
    if !ruta_local.is_empty() {
        let locales = git_local::obtener_commits_locales(Path::new(ruta_local), 20);
        if !locales.is_empty() {
            return Ok(RespuestaCommitsProyecto {
                fuente: Some("local".into()),
                commits: locales,
            });
        }
    }

    let repo = proyecto.repositorio_github.trim();
    if !repo.is_empty() {
        let token = ajustes::obtener_token_github(&estado.bd).await?;
        let remotos =
            github::obtener_commits_github(&estado.http, token.as_deref(), repo, 20).await?;
        return Ok(RespuestaCommitsProyecto {
            fuente: Some("github".into()),
            commits: remotos,
        });
    }

    Ok(RespuestaCommitsProyecto {
        fuente: None,
        commits: Vec::new(),
    })
}

#[tauri::command]
pub async fn obtener_estado_git(
    estado: State<'_, EstadoLocal>,
    proyecto_id: i64,
) -> ResultadoDominio<EstadoGit> {
    let proyecto = proyectos::obtener_proyecto(&estado.bd, proyecto_id)
        .await?
        .ok_or_else(|| ErrorDominio::NoEncontrado("Proyecto no encontrado.".into()))?;

    Ok(git_local::obtener_estado_git(Path::new(
        proyecto.ruta_local.trim(),
    )))
}

#[tauri::command]
pub async fn listar_releases(
    estado: State<'_, EstadoLocal>,
    proyecto_id: i64,
) -> ResultadoDominio<Vec<Release>> {
    releases::listar_releases(&estado.bd, proyecto_id).await
}

#[tauri::command]
pub async fn crear_release(
    estado: State<'_, EstadoLocal>,
    proyecto_id: i64,
    dto: CrearReleaseDto,
) -> ResultadoDominio<RespuestaCrearRelease> {
    let proyecto = proyectos::obtener_proyecto(&estado.bd, proyecto_id)
        .await?
        .ok_or_else(|| ErrorDominio::NoEncontrado("Proyecto no encontrado.".into()))?;

    let release = releases::crear_release_transaccion(&estado.bd, proyecto_id, &dto).await?;

    let resultado_git = if dto.hacer_commit && !proyecto.ruta_local.trim().is_empty() {
        let mensaje = if dto.titulo.trim().is_empty() {
            format!("chore(release): {}", dto.version.trim())
        } else {
            dto.titulo.trim().to_string()
        };
        Some(git_local::commitear_y_pushear_local(
            Path::new(proyecto.ruta_local.trim()),
            &mensaje,
            dto.hacer_push,
        ))
    } else {
        None
    };

    if let Ok(actualizado) = proyectos::obtener_proyecto(&estado.bd, proyecto_id).await {
        if let Some(p) = actualizado.filter(|p| p.pendiente_sync) {
            let estado_clon = estado.inner().clone();
            tauri::async_runtime::spawn(async move {
                let _ = cliente_vps::sincronizar_proyecto(&estado_clon, &p).await;
            });
        }
    }

    Ok(RespuestaCrearRelease {
        release,
        resultado_git,
    })
}
