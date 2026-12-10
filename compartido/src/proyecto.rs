//! Modelos, DTOs y reglas de negocio para proyectos y aplicaciones en producción.

use crate::errores::{ErrorDominio, ResultadoDominio};
use serde::{Deserialize, Serialize};
use std::str::FromStr;

/// Estado del ciclo de vida de un proyecto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum EstadoProyecto {
    #[default]
    Pruebas,
    Produccion,
    Mantenimiento,
    Finalizado,
    Cancelado,
}

impl EstadoProyecto {
    /// Devuelve la representación textual persistida en base de datos.
    pub fn como_str(&self) -> &'static str {
        match self {
            Self::Pruebas => "pruebas",
            Self::Produccion => "produccion",
            Self::Mantenimiento => "mantenimiento",
            Self::Finalizado => "finalizado",
            Self::Cancelado => "cancelado",
        }
    }
}

impl FromStr for EstadoProyecto {
    type Err = ErrorDominio;

    fn from_str(valor: &str) -> Result<Self, Self::Err> {
        match valor.trim().to_ascii_lowercase().as_str() {
            "pruebas" | "testing" => Ok(Self::Pruebas),
            "produccion" | "production" => Ok(Self::Produccion),
            "mantenimiento" | "maintenance" => Ok(Self::Mantenimiento),
            "finalizado" | "finished" => Ok(Self::Finalizado),
            "cancelado" | "cancelled" => Ok(Self::Cancelado),
            otro => Err(ErrorDominio::Validacion(format!(
                "Estado de proyecto no válido: {otro}"
            ))),
        }
    }
}

/// Ámbito al que pertenece un proyecto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AmbitoProyecto {
    #[default]
    Personal,
    Oficina,
}

impl AmbitoProyecto {
    /// Devuelve la representación textual persistida en base de datos.
    pub fn como_str(&self) -> &'static str {
        match self {
            Self::Personal => "personal",
            Self::Oficina => "oficina",
        }
    }
}

impl FromStr for AmbitoProyecto {
    type Err = ErrorDominio;

    fn from_str(valor: &str) -> Result<Self, Self::Err> {
        match valor.trim().to_ascii_lowercase().as_str() {
            "personal" => Ok(Self::Personal),
            "oficina" => Ok(Self::Oficina),
            otro => Err(ErrorDominio::Validacion(format!(
                "Ámbito de proyecto no válido: {otro}"
            ))),
        }
    }
}

/// Componente semántico a incrementar en una versión.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParteSemver {
    Parche,
    Menor,
    Mayor,
}

/// Entidad completa de proyecto en la base de datos local de Nexo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proyecto {
    pub id: i64,
    pub clave_sync: String,
    pub nombre: String,
    pub descripcion: String,
    pub version: String,
    pub estado: EstadoProyecto,
    pub ambito: AmbitoProyecto,
    pub publicar_en_oficina: bool,
    pub url_produccion: String,
    pub ruta_local: String,
    pub repositorio_github: String,
    pub url_notebook_ia: String,
    pub agente_ia: String,
    pub fecha_limite: Option<String>,
    pub pendiente_sync: bool,
    pub notas_pendientes: Option<i64>,
    pub creado_en: String,
    pub actualizado_en: String,
}

impl Proyecto {
    /// Indica si el proyecto cumple las condiciones para mostrarse en el catálogo de oficina.
    pub fn es_publicable_en_oficina(&self) -> bool {
        self.publicar_en_oficina && self.estado == EstadoProyecto::Produccion
    }
}

/// Datos de entrada para crear un proyecto local.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrearProyectoDto {
    pub nombre: String,
    #[serde(default)]
    pub descripcion: String,
    #[serde(default = "version_inicial")]
    pub version: String,
    #[serde(default)]
    pub estado: EstadoProyecto,
    #[serde(default)]
    pub ambito: AmbitoProyecto,
    #[serde(default)]
    pub publicar_en_oficina: bool,
    #[serde(default)]
    pub url_produccion: String,
    #[serde(default)]
    pub ruta_local: String,
    #[serde(default)]
    pub repositorio_github: String,
    #[serde(default)]
    pub url_notebook_ia: String,
    #[serde(default)]
    pub agente_ia: String,
    #[serde(default)]
    pub fecha_limite: Option<String>,
}

/// Datos parciales para actualizar un proyecto existente.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActualizarProyectoDto {
    pub nombre: Option<String>,
    pub descripcion: Option<String>,
    pub version: Option<String>,
    pub estado: Option<EstadoProyecto>,
    pub ambito: Option<AmbitoProyecto>,
    pub publicar_en_oficina: Option<bool>,
    pub url_produccion: Option<String>,
    pub ruta_local: Option<String>,
    pub repositorio_github: Option<String>,
    pub url_notebook_ia: Option<String>,
    pub agente_ia: Option<String>,
    pub fecha_limite: Option<Option<String>>,
}

/// Aplicación visible en el catálogo de producción de la VPS para la oficina.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppProduccion {
    pub clave_sync: String,
    pub nombre: String,
    pub descripcion: String,
    pub version: String,
    pub url_produccion: String,
    pub repositorio_github: String,
    pub activa: bool,
    pub tickets_abiertos: i64,
    pub actualizado_en: String,
}

/// Payload enviado desde `Nexo.exe` hacia la VPS al sincronizar una app publicada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SincronizarAppProduccionDto {
    pub nombre: String,
    #[serde(default)]
    pub descripcion: String,
    pub version: String,
    #[serde(default)]
    pub url_produccion: String,
    #[serde(default)]
    pub repositorio_github: String,
    pub activa: bool,
}

fn version_inicial() -> String {
    "v0.1.0".to_string()
}

/// Valida y limpia el nombre de un proyecto (entre 1 y 120 caracteres).
pub fn validar_nombre_proyecto(nombre: &str) -> ResultadoDominio<String> {
    let limpio = nombre.trim();
    if limpio.is_empty() {
        return Err(ErrorDominio::Validacion(
            "El nombre del proyecto es obligatorio.".into(),
        ));
    }
    if limpio.chars().count() > 120 {
        return Err(ErrorDominio::Validacion(
            "El nombre del proyecto no puede superar los 120 caracteres.".into(),
        ));
    }
    Ok(limpio.to_string())
}

/// Valida que el repositorio GitHub sea vacío o tenga el formato `propietario/repositorio`.
pub fn validar_repositorio_github(repo: &str) -> ResultadoDominio<String> {
    let limpio = repo.trim();
    if limpio.is_empty() {
        return Ok(String::new());
    }

    let partes: Vec<&str> = limpio.split('/').collect();
    if partes.len() != 2 {
        return Err(ErrorDominio::Validacion(
            "El repositorio de GitHub debe tener el formato propietario/repositorio.".into(),
        ));
    }

    let es_segmento_valido = |seg: &str| {
        !seg.is_empty()
            && !seg.starts_with('.')
            && seg
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };

    if !es_segmento_valido(partes[0]) || !es_segmento_valido(partes[1]) {
        return Err(ErrorDominio::Validacion(
            "El nombre del propietario o repositorio en GitHub contiene caracteres no válidos."
                .into(),
        ));
    }

    Ok(limpio.to_string())
}

/// Incrementa una versión SemVer (`vX.Y.Z` o `X.Y.Z`) devolviendo siempre formato `vX.Y.Z`.
pub fn incrementar_version(actual: &str, parte: ParteSemver) -> ResultadoDominio<String> {
    let sin_prefijo = actual.trim().trim_start_matches(['v', 'V']);
    let mut segmentos = sin_prefijo.split('.');

    let mayor = segmentos
        .next()
        .and_then(|s| s.parse::<u64>().ok())
        .ok_or_else(|| {
            ErrorDominio::Validacion(format!("Formato de versión SemVer no válido: {actual}"))
        })?;
    let menor = segmentos
        .next()
        .and_then(|s| s.parse::<u64>().ok())
        .ok_or_else(|| {
            ErrorDominio::Validacion(format!("Formato de versión SemVer no válido: {actual}"))
        })?;
    let parche_raw = segmentos.next().ok_or_else(|| {
        ErrorDominio::Validacion(format!("Formato de versión SemVer no válido: {actual}"))
    })?;
    // Ignorar sufijos opcionales tipo -beta.1 al incrementar versión base
    let parche_num = parche_raw
        .split(['-', '+'])
        .next()
        .and_then(|s| s.parse::<u64>().ok())
        .ok_or_else(|| {
            ErrorDominio::Validacion(format!("Formato de versión SemVer no válido: {actual}"))
        })?;

    if segmentos.next().is_some() {
        return Err(ErrorDominio::Validacion(format!(
            "Formato de versión SemVer no válido: {actual}"
        )));
    }

    let (nuevo_mayor, nuevo_menor, nuevo_parche) = match parte {
        ParteSemver::Mayor => (mayor + 1, 0, 0),
        ParteSemver::Menor => (mayor, menor + 1, 0),
        ParteSemver::Parche => (mayor, menor, parche_num + 1),
    };

    Ok(format!("v{nuevo_mayor}.{nuevo_menor}.{nuevo_parche}"))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn incrementa_version_semver_correctamente() {
        assert_eq!(
            incrementar_version("v1.2.3", ParteSemver::Parche).unwrap(),
            "v1.2.4"
        );
        assert_eq!(
            incrementar_version("1.2.3", ParteSemver::Menor).unwrap(),
            "v1.3.0"
        );
        assert_eq!(
            incrementar_version("v1.2.3", ParteSemver::Mayor).unwrap(),
            "v2.0.0"
        );
        assert!(incrementar_version("invalida", ParteSemver::Parche).is_err());
    }

    #[test]
    fn valida_formato_repositorio_github() {
        assert_eq!(validar_repositorio_github("  ").unwrap(), "");
        assert_eq!(
            validar_repositorio_github("mi-org/nexo-app").unwrap(),
            "mi-org/nexo-app"
        );
        assert!(validar_repositorio_github("solo-nombre").is_err());
        assert!(validar_repositorio_github("org/repo/extra").is_err());
        assert!(validar_repositorio_github("org/repo con espacios").is_err());
    }

    #[test]
    fn determina_si_proyecto_es_publicable_en_oficina() {
        let mut proyecto = Proyecto {
            id: 1,
            clave_sync: "uuid-1".into(),
            nombre: "Facturación".into(),
            descripcion: String::new(),
            version: "v1.0.0".into(),
            estado: EstadoProyecto::Produccion,
            ambito: AmbitoProyecto::Oficina,
            publicar_en_oficina: true,
            url_produccion: "https://facturacion.empresa.local".into(),
            ruta_local: String::new(),
            repositorio_github: "empresa/facturacion".into(),
            url_notebook_ia: String::new(),
            agente_ia: String::new(),
            fecha_limite: None,
            pendiente_sync: false,
            notas_pendientes: None,
            creado_en: String::new(),
            actualizado_en: String::new(),
        };

        assert!(proyecto.es_publicable_en_oficina());

        proyecto.estado = EstadoProyecto::Pruebas;
        assert!(!proyecto.es_publicable_en_oficina());

        proyecto.estado = EstadoProyecto::Produccion;
        proyecto.publicar_en_oficina = false;
        assert!(!proyecto.es_publicable_en_oficina());
    }
}
