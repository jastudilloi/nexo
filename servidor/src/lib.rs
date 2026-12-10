//! Librería principal de `nexo-servidor` para ejecución en VPS y pruebas de integración.

pub mod bd;
pub mod configuracion;
pub mod errores;
pub mod estado;
pub mod middleware;
pub mod rutas;
pub mod servicios;

use crate::estado::EstadoServidor;
use axum::http::{HeaderValue, Method};
use axum::Router;
use tower_http::cors::{AllowOrigin, Any, CorsLayer};
use tower_http::trace::TraceLayer;

/// Construye la aplicación Axum completa lista para servir peticiones HTTP.
pub fn construir_aplicacion(estado: EstadoServidor) -> Router {
    let cors = construir_cors(&estado.config.cors_origenes);

    rutas::construir_enrutador(estado)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
}

fn construir_cors(origenes: &[String]) -> CorsLayer {
    let base = CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers(Any);

    if origenes.is_empty() {
        base.allow_origin(Any)
    } else {
        let valores: Vec<HeaderValue> = origenes
            .iter()
            .filter_map(|o| HeaderValue::from_str(o).ok())
            .collect();
        base.allow_origin(AllowOrigin::list(valores))
    }
}
