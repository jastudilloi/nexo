//! Modelos y validaciones para eventos personalizados del calendario.

use crate::errores::{ErrorDominio, ResultadoDominio};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

/// Categoría de evento en la agenda de Nexo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CategoriaEvento {
    Prueba,
    Tarea,
    Entrega,
    Recordatorio,
    #[default]
    Otro,
}

impl CategoriaEvento {
    /// Devuelve la representación textual persistida en SQLite.
    pub fn como_str(&self) -> &'static str {
        match self {
            Self::Prueba => "prueba",
            Self::Tarea => "tarea",
            Self::Entrega => "entrega",
            Self::Recordatorio => "recordatorio",
            Self::Otro => "otro",
        }
    }

    /// Color hexadecimal sugerido por defecto para la categoría.
    pub fn color_por_defecto(&self) -> &'static str {
        match self {
            Self::Prueba => "#f43f5e",
            Self::Tarea => "#38bdf8",
            Self::Entrega => "#f59e0b",
            Self::Recordatorio => "#a855f7",
            Self::Otro => "#10b981",
        }
    }
}

impl FromStr for CategoriaEvento {
    type Err = ErrorDominio;

    fn from_str(valor: &str) -> Result<Self, Self::Err> {
        match valor.trim().to_ascii_lowercase().as_str() {
            "prueba" => Ok(Self::Prueba),
            "tarea" => Ok(Self::Tarea),
            "entrega" => Ok(Self::Entrega),
            "recordatorio" => Ok(Self::Recordatorio),
            "otro" => Ok(Self::Otro),
            otro => Err(ErrorDominio::Validacion(format!(
                "Categoría de evento no válida: {otro}"
            ))),
        }
    }
}

/// Evento personalizado registrado en el calendario local.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventoCalendario {
    pub id: i64,
    pub titulo: String,
    pub fecha_evento: String,
    pub categoria: CategoriaEvento,
    pub color: String,
    pub notas: String,
    pub proyecto_id: Option<i64>,
    pub nombre_proyecto: Option<String>,
    pub completado: bool,
    pub creado_en: String,
}

/// Datos de entrada para crear un evento en el calendario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrearEventoCalendarioDto {
    pub titulo: String,
    pub fecha_evento: String,
    #[serde(default)]
    pub categoria: CategoriaEvento,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub notas: String,
    #[serde(default)]
    pub proyecto_id: Option<i64>,
    #[serde(default)]
    pub completado: bool,
}

/// Datos parciales para modificar un evento existente.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActualizarEventoCalendarioDto {
    pub titulo: Option<String>,
    pub fecha_evento: Option<String>,
    pub categoria: Option<CategoriaEvento>,
    pub color: Option<String>,
    pub notas: Option<String>,
    pub proyecto_id: Option<Option<i64>>,
    pub completado: Option<bool>,
}

/// Valida una fecha calendario estricta en formato `YYYY-MM-DD`.
pub fn validar_fecha_iso(fecha: &str) -> ResultadoDominio<String> {
    let limpia = fecha.trim();
    NaiveDate::parse_from_str(limpia, "%Y-%m-%d").map_err(|_| {
        ErrorDominio::Validacion("La fecha debe tener formato válido YYYY-MM-DD.".into())
    })?;
    Ok(limpia.to_string())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn valida_fecha_iso_estricta() {
        assert_eq!(validar_fecha_iso("2026-12-10").unwrap(), "2026-12-10");
        assert!(validar_fecha_iso("2026-02-30").is_err());
        assert!(validar_fecha_iso("10/12/2026").is_err());
    }
}
