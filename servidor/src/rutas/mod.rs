//! Enrutador principal de `nexo-servidor`.

use crate::estado::EstadoServidor;
use axum::routing::get;
use axum::Router;

pub mod apps_produccion;
pub mod autenticacion;
pub mod eventos;
pub mod salud;
pub mod tickets;

/// Construye el `Router` completo con el estado del servidor.
pub fn construir_enrutador(estado: EstadoServidor) -> Router {
    Router::new()
        .route("/api/salud", get(salud::verificar_salud))
        .merge(autenticacion::enrutador())
        .merge(apps_produccion::enrutador())
        .merge(tickets::enrutador())
        .merge(eventos::enrutador())
        .with_state(estado)
}
