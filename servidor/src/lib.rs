//! Librería principal de `nexo-servidor` para ejecución en VPS y pruebas de integración.

pub mod bd;
pub mod configuracion;
pub mod errores;
pub mod estado;
pub mod middleware;
pub mod rutas;
pub mod servicios;

use crate::estado::EstadoServidor;
use axum::extract::Request;
use axum::http::header::{REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS, X_FRAME_OPTIONS};
use axum::http::{HeaderValue, Method};
use axum::middleware::Next;
use axum::response::Response;
use axum::Router;
use tower_http::cors::{AllowOrigin, Any, CorsLayer};
use tower_http::trace::TraceLayer;

const ORIGENES_DEFECTO: &[&str] = &[
    "http://tauri.localhost",
    "https://tauri.localhost",
    "tauri://localhost",
    "http://localhost:4720",
    "http://localhost:4721",
];

/// Construye la aplicación Axum completa lista para servir peticiones HTTP.
pub fn construir_aplicacion(estado: EstadoServidor) -> Router {
    let cors = construir_cors(&estado.config.cors_origenes);

    rutas::construir_enrutador(estado)
        .layer(axum::middleware::from_fn(agregar_cabeceras_seguridad))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
}

async fn agregar_cabeceras_seguridad(solicitud: Request, siguiente: Next) -> Response {
    let mut respuesta = siguiente.run(solicitud).await;
    let cabeceras = respuesta.headers_mut();
    cabeceras.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    cabeceras.insert(X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    cabeceras.insert(REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    respuesta
}

fn construir_cors(origenes: &[String]) -> CorsLayer {
    let valores: Vec<HeaderValue> = if origenes.is_empty() {
        ORIGENES_DEFECTO
            .iter()
            .filter_map(|o| HeaderValue::from_str(o).ok())
            .collect()
    } else {
        origenes
            .iter()
            .filter_map(|o| HeaderValue::from_str(o).ok())
            .collect()
    };

    CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers(Any)
        .allow_origin(AllowOrigin::list(valores))
}
