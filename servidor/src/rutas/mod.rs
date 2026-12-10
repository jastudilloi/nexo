//! Enrutador principal de `nexo-servidor`.

use crate::estado::EstadoServidor;
use axum::routing::get;
use axum::Router;

pub mod autenticacion;
pub mod salud;

/// Construye el `Router` completo con el estado del servidor.
pub fn construir_enrutador(estado: EstadoServidor) -> Router {
    Router::new()
        .route("/api/salud", get(salud::verificar_salud))
        .merge(autenticacion::enrutador())
        .with_state(estado)
}
