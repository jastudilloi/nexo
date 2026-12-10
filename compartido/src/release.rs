//! Modelos de releases documentadas, commits Git y validación de Conventional Commits.

use crate::nota::TipoNota;
use serde::{Deserialize, Serialize};

/// Nota resumida asociada a una release publicada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotaRelease {
    pub id: i64,
    pub contenido: String,
    pub tipo: TipoNota,
}

/// Versión documentada de un proyecto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    pub id: i64,
    pub proyecto_id: i64,
    pub version: String,
    pub titulo: String,
    pub resumen: String,
    pub creado_en: String,
    pub notas: Vec<NotaRelease>,
}

/// Datos de entrada para documentar una nueva actualización y ejecutar Git opcionalmente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrearReleaseDto {
    pub version: String,
    #[serde(default)]
    pub titulo: String,
    #[serde(default)]
    pub resumen: String,
    #[serde(default)]
    pub hacer_commit: bool,
    #[serde(default)]
    pub hacer_push: bool,
}

/// Elemento de historial de commits (local o remoto de GitHub).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InfoCommit {
    pub hash: String,
    pub mensaje: String,
    pub autor: String,
    pub fecha: String,
}

/// Estado del repositorio Git local asociado a un proyecto.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EstadoGit {
    pub es_repositorio: bool,
    pub rama: String,
    pub tiene_remoto: bool,
    pub archivos_modificados: usize,
    pub vista_previa_archivos: Vec<String>,
}

/// Resultado de ejecutar commit y/o push automático tras documentar una actualización.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResultadoCommitGit {
    pub commiteado: bool,
    pub pusheado: bool,
    pub hash: Option<String>,
    pub error: Option<String>,
}

/// Tipos estándar de Conventional Commits utilizados en la guía integrada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoCommitConvencional {
    Feat,
    Fix,
    Docs,
    Style,
    Refactor,
    Perf,
    Test,
    Chore,
    Build,
    Ci,
}

impl TipoCommitConvencional {
    /// Prefijo textual del tipo de commit.
    pub fn prefijo(&self) -> &'static str {
        match self {
            Self::Feat => "feat",
            Self::Fix => "fix",
            Self::Docs => "docs",
            Self::Style => "style",
            Self::Refactor => "refactor",
            Self::Perf => "perf",
            Self::Test => "test",
            Self::Chore => "chore",
            Self::Build => "build",
            Self::Ci => "ci",
        }
    }
}

const TIPOS_VALIDOS: &[&str] = &[
    "feat", "fix", "docs", "style", "refactor", "perf", "test", "chore", "build", "ci",
];

/// Verifica si un mensaje cumple el formato `tipo(alcance): descripción` o `tipo: descripción`.
pub fn validar_mensaje_commit_convencional(mensaje: &str) -> bool {
    let primera_linea = mensaje.lines().next().unwrap_or("").trim();
    let Some((cabecera, descripcion)) = primera_linea.split_once(": ") else {
        return false;
    };

    if descripcion.trim().chars().count() < 3 {
        return false;
    }

    let cabecera_sin_breaking = cabecera.strip_suffix('!').unwrap_or(cabecera);

    if let Some((tipo, resto)) = cabecera_sin_breaking.split_once('(') {
        let Some(alcance) = resto.strip_suffix(')') else {
            return false;
        };
        let alcance_valido = !alcance.is_empty()
            && alcance
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        TIPOS_VALIDOS.contains(&tipo) && alcance_valido
    } else {
        TIPOS_VALIDOS.contains(&cabecera_sin_breaking)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn valida_conventional_commits() {
        assert!(validar_mensaje_commit_convencional(
            "feat(tickets): agregar visor de capturas"
        ));
        assert!(validar_mensaje_commit_convencional(
            "fix!: corregir bloqueo en arranque"
        ));
        assert!(validar_mensaje_commit_convencional(
            "docs: actualizar guía de despliegue"
        ));
        assert!(!validar_mensaje_commit_convencional("subiendo cambios"));
        assert!(!validar_mensaje_commit_convencional("feat(): sin alcance"));
        assert!(!validar_mensaje_commit_convencional("feat(ui): ok"));
    }
}
