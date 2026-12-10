//! Rutas HTTP para consultar y sincronizar aplicaciones en producción.

use crate::bd::apps_produccion;
use crate::errores::ErrorApi;
use crate::estado::EstadoServidor;
use crate::middleware::autenticacion::{SoloAdministrador, UsuarioAutenticado};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Json, Router};
use nexo_compartido::errores::ErrorDominio;
use nexo_compartido::proyecto::{AppProduccion, SincronizarAppProduccionDto};
use nexo_compartido::ticket::EventoTiempoReal;

/// Registra las rutas del catálogo de aplicaciones en producción.
pub fn enrutador() -> Router<EstadoServidor> {
    Router::new()
        .route("/api/oficina/apps", get(listar_apps_oficina))
        .route(
            "/api/admin/apps/{clave_sync}",
            put(sincronizar_app_admin).delete(desactivar_app_admin),
        )
}

async fn listar_apps_oficina(
    State(estado): State<EstadoServidor>,
    UsuarioAutenticado(_usuario): UsuarioAutenticado,
) -> Result<Json<Vec<AppProduccion>>, ErrorApi> {
    let apps = apps_produccion::listar_apps_activas(&estado.bd).await?;
    Ok(Json(apps))
}

async fn sincronizar_app_admin(
    State(estado): State<EstadoServidor>,
    SoloAdministrador(_admin): SoloAdministrador,
    Path(clave_sync): Path<String>,
    Json(dto): Json<SincronizarAppProduccionDto>,
) -> Result<Json<AppProduccion>, ErrorApi> {
    let app = apps_produccion::sincronizar_app(&estado.bd, &clave_sync, &dto).await?;
    estado.eventos.publicar(EventoTiempoReal::AppsActualizadas);
    Ok(Json(app))
}

async fn desactivar_app_admin(
    State(estado): State<EstadoServidor>,
    SoloAdministrador(_admin): SoloAdministrador,
    Path(clave_sync): Path<String>,
) -> Result<StatusCode, ErrorApi> {
    let modificada = apps_produccion::desactivar_app(&estado.bd, &clave_sync).await?;
    if !modificada {
        return Err(ErrorApi(ErrorDominio::NoEncontrado(
            "Aplicación no encontrada.".into(),
        )));
    }
    estado.eventos.publicar(EventoTiempoReal::AppsActualizadas);
    Ok(StatusCode::NO_CONTENT)
}
