//! Ruta de comprobación de salud del servidor.

use axum::Json;
use serde::Serialize;

/// Respuesta del endpoint `GET /api/salud`.
#[derive(Debug, Serialize)]
pub struct RespuestaSalud {
    pub estado: &'static str,
    pub servicio: &'static str,
    pub version: &'static str,
}

/// Comprueba que el servidor HTTP está operativo (usado por Docker HEALTHCHECK y clientes).
pub async fn verificar_salud() -> Json<RespuestaSalud> {
    Json(RespuestaSalud {
        estado: "ok",
        servicio: "nexo-servidor",
        version: env!("CARGO_PKG_VERSION"),
    })
}
