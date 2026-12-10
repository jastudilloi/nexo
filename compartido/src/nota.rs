//! Modelos, DTOs y validaciones de notas técnicas asociadas a proyectos.

use crate::errores::{ErrorDominio, ResultadoDominio};
use serde::{Deserialize, Serialize};
use std::str::FromStr;

/// Categoría de una nota dentro de un proyecto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TipoNota {
    Mejora,
    Error,
    Actualizacion,
    #[default]
    General,
}

impl TipoNota {
    /// Devuelve la representación textual persistida en SQLite.
    pub fn como_str(&self) -> &'static str {
        match self {
            Self::Mejora => "mejora",
            Self::Error => "error",
            Self::Actualizacion => "actualizacion",
            Self::General => "general",
        }
    }
}

impl FromStr for TipoNota {
    type Err = ErrorDominio;

    fn from_str(valor: &str) -> Result<Self, Self::Err> {
        match valor.trim().to_ascii_lowercase().as_str() {
            "mejora" | "improvement" => Ok(Self::Mejora),
            "error" | "bug" => Ok(Self::Error),
            "actualizacion" | "update" => Ok(Self::Actualizacion),
            "general" => Ok(Self::General),
            otro => Err(ErrorDominio::Validacion(format!(
                "Tipo de nota no válido: {otro}"
            ))),
        }
    }
}

/// Nota o tarea perteneciente a un proyecto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Nota {
    pub id: i64,
    pub proyecto_id: i64,
    pub contenido: String,
    pub tipo: TipoNota,
    pub completada: bool,
    pub release_id: Option<i64>,
    pub ticket_remoto_id: Option<i64>,
    pub fecha_limite: Option<String>,
    pub creado_en: String,
}

/// Datos para crear una nota en un proyecto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrearNotaDto {
    pub contenido: String,
    #[serde(default)]
    pub tipo: TipoNota,
    #[serde(default)]
    pub fecha_limite: Option<String>,
    #[serde(default)]
    pub ticket_remoto_id: Option<i64>,
}

/// Datos parciales para actualizar una nota existente.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActualizarNotaDto {
    pub contenido: Option<String>,
    pub tipo: Option<TipoNota>,
    pub completada: Option<bool>,
    pub fecha_limite: Option<Option<String>>,
}

/// Valida que el contenido de la nota no esté vacío ni supere los 2000 caracteres.
pub fn validar_contenido_nota(contenido: &str) -> ResultadoDominio<String> {
    let limpio = contenido.trim();
    if limpio.is_empty() {
        return Err(ErrorDominio::Validacion(
            "El contenido de la nota es obligatorio.".into(),
        ));
    }
    if limpio.chars().count() > 2000 {
        return Err(ErrorDominio::Validacion(
            "El contenido de la nota no puede superar los 2000 caracteres.".into(),
        ));
    }
    Ok(limpio.to_string())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn valida_contenido_de_nota() {
        assert_eq!(
            validar_contenido_nota("  Corregir filtro  ").unwrap(),
            "Corregir filtro"
        );
        assert!(validar_contenido_nota("   ").is_err());
    }
}
