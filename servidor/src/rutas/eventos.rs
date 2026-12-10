//! Ruta SSE (`GET /api/eventos`) para notificaciones en tiempo real.

use crate::errores::ErrorApi;
use crate::estado::EstadoServidor;
use crate::servicios::seguridad::validar_token;
use axum::extract::{Query, State};
use axum::http::header::AUTHORIZATION;
use axum::http::HeaderMap;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::get;
use axum::Router;
use futures_util::stream::Stream;
use nexo_compartido::errores::ErrorDominio;
use serde::Deserialize;
use std::convert::Infallible;
use std::time::Duration;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

#[derive(Debug, Deserialize)]
struct ConsultaEventos {
    token: Option<String>,
}

/// Registra el endpoint SSE `/api/eventos`.
pub fn enrutador() -> Router<EstadoServidor> {
    Router::new().route("/api/eventos", get(suscribir_eventos))
}

async fn suscribir_eventos(
    State(estado): State<EstadoServidor>,
    cabeceras: HeaderMap,
    Query(consulta): Query<ConsultaEventos>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, ErrorApi> {
    let token_header = cabeceras
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| {
            v.strip_prefix("Bearer ")
                .or_else(|| v.strip_prefix("bearer "))
        })
        .map(str::trim);

    let token = token_header
        .or_else(|| consulta.token.as_deref().map(str::trim))
        .filter(|t| !t.is_empty())
        .ok_or_else(|| {
            ErrorApi(ErrorDominio::NoAutorizado(
                "Falta token de sesión para suscripción SSE.".into(),
            ))
        })?;

    validar_token(&estado.config.jwt_secreto, token).map_err(ErrorApi)?;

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
