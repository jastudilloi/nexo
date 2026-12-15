//! Conversión uniforme de errores de dominio y SQLx hacia respuestas HTTP JSON.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use nexo_compartido::errores::ErrorDominio;

/// Envoltorio HTTP para `ErrorDominio`.
#[derive(Debug)]
pub struct ErrorApi(pub ErrorDominio);

impl From<ErrorDominio> for ErrorApi {
    fn from(error: ErrorDominio) -> Self {
        Self(error)
    }
}

impl From<sqlx::Error> for ErrorApi {
    fn from(error: sqlx::Error) -> Self {
        tracing::error!("Error de SQLite en servidor: {error}");
        match error {
            sqlx::Error::RowNotFound => {
                Self(ErrorDominio::NoEncontrado("Registro no encontrado.".into()))
            }
            sqlx::Error::Database(db_err) if db_err.is_unique_violation() => Self(
                ErrorDominio::Conflicto("Ya existe un registro con ese identificador.".into()),
            ),
            _ => Self(ErrorDominio::Interno(
                "Error interno al consultar la base de datos.".into(),
            )),
        }
    }
}

impl IntoResponse for ErrorApi {
    fn into_response(self) -> Response {
        let estado = match &self.0 {
            ErrorDominio::Validacion(_) => StatusCode::BAD_REQUEST,
            ErrorDominio::NoAutorizado(_) => StatusCode::UNAUTHORIZED,
            ErrorDominio::Prohibido(_) => StatusCode::FORBIDDEN,
            ErrorDominio::NoEncontrado(_) => StatusCode::NOT_FOUND,
            ErrorDominio::Conflicto(_) => StatusCode::CONFLICT,
            ErrorDominio::DemasiadasSolicitudes(_) => StatusCode::TOO_MANY_REQUESTS,
            ErrorDominio::Externo(_) => StatusCode::BAD_GATEWAY,
            ErrorDominio::Interno(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };

        (estado, Json(self.0)).into_response()
    }
}
