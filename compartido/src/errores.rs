//! Errores de dominio serializables para respuestas HTTP y comandos Tauri.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Error uniforme del dominio Nexo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Error)]
#[serde(tag = "codigo", content = "mensaje", rename_all = "snake_case")]
pub enum ErrorDominio {
    #[error("Error de validación: {0}")]
    Validacion(String),
    #[error("Recurso no encontrado: {0}")]
    NoEncontrado(String),
    #[error("No autorizado: {0}")]
    NoAutorizado(String),
    #[error("Acceso prohibido: {0}")]
    Prohibido(String),
    #[error("Conflicto de estado: {0}")]
    Conflicto(String),
    #[error("Demasiadas solicitudes: {0}")]
    DemasiadasSolicitudes(String),
    #[error("Error en servicio externo: {0}")]
    Externo(String),
    #[error("Error interno: {0}")]
    Interno(String),
}

/// Alias estándar de resultado para el dominio Nexo.
pub type ResultadoDominio<T> = Result<T, ErrorDominio>;
