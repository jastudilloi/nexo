//! Ruta SSE (`GET /api/eventos`) para notificaciones en tiempo real.

use crate::errores::ErrorApi;
use crate::estado::EstadoServidor;
use crate::middleware::autenticacion::UsuarioAutenticado;
use axum::extract::State;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::get;
use axum::Router;
use futures_util::stream::Stream;
use std::convert::Infallible;
use std::time::Duration;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

/// Registra el endpoint SSE `/api/eventos`.
pub fn enrutador() -> Router<EstadoServidor> {
    Router::new().route("/api/eventos", get(suscribir_eventos))
}

async fn suscribir_eventos(
    State(estado): State<EstadoServidor>,
    UsuarioAutenticado(_usuario): UsuarioAutenticado,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, ErrorApi> {
    let receptor = estado.eventos.suscribir();
    let stream = BroadcastStream::new(receptor).filter_map(|resultado| match resultado {
        Ok(evento) => match serde_json::to_string(&evento) {
            Ok(json) => Some(Ok(Event::default().event("nexo").data(json))),
            Err(_) => None,
        },
        Err(_) => None,
    });

    Ok(Sse::new(stream).keep_alive(KeepAlive::new().interval(Duration::from_secs(25))))
}
