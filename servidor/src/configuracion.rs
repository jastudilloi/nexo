//! Lectura y validación de configuración del servidor desde variables de entorno.

use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use std::env;
use std::path::PathBuf;

/// Parámetros de ejecución de `nexo-servidor`.
#[derive(Debug, Clone)]
pub struct ConfiguracionServidor {
    pub host: String,
    pub puerto: u16,
    pub ruta_bd: PathBuf,
    pub ruta_adjuntos: PathBuf,
    pub jwt_secreto: String,
    pub jwt_horas: i64,
    pub admin_usuario: String,
    pub admin_contrasena: Option<String>,
    pub admin_nombre: String,
    pub clave_oficina: Option<String>,
    pub adjuntos_publicos: bool,
    pub cors_origenes: Vec<String>,
}

impl ConfiguracionServidor {
    /// Carga la configuración desde variables de entorno `NEXO_*` (con `.env` si existe).
    pub fn desde_entorno() -> ResultadoDominio<Self> {
        let _ = dotenvy::dotenv();

        let host = leer_cadena_no_vacia("NEXO_HOST").unwrap_or_else(|| "0.0.0.0".into());

        let puerto = match env::var("NEXO_PUERTO") {
            Ok(raw) if !raw.trim().is_empty() => raw.trim().parse::<u16>().map_err(|_| {
                ErrorDominio::Validacion("NEXO_PUERTO debe ser un número de puerto válido.".into())
            })?,
            _ => 4810,
        };

        let ruta_bd = PathBuf::from(
            leer_cadena_no_vacia("NEXO_RUTA_BD").unwrap_or_else(|| "./datos/nexo_vps.db".into()),
        );
        let ruta_adjuntos = PathBuf::from(
            leer_cadena_no_vacia("NEXO_RUTA_ADJUNTOS").unwrap_or_else(|| "./datos/adjuntos".into()),
        );

        let jwt_secreto = leer_cadena_no_vacia("NEXO_JWT_SECRETO").ok_or_else(|| {
            ErrorDominio::Validacion(
                "La variable NEXO_JWT_SECRETO es obligatoria para iniciar el servidor.".into(),
            )
        })?;
        if jwt_secreto.chars().count() < 16 {
            return Err(ErrorDominio::Validacion(
                "NEXO_JWT_SECRETO debe tener al menos 16 caracteres.".into(),
            ));
        }

        let jwt_horas = match env::var("NEXO_JWT_HORAS") {
            Ok(raw) if !raw.trim().is_empty() => {
                let horas = raw.trim().parse::<i64>().map_err(|_| {
                    ErrorDominio::Validacion("NEXO_JWT_HORAS debe ser un entero positivo.".into())
                })?;
                if horas <= 0 {
                    return Err(ErrorDominio::Validacion(
                        "NEXO_JWT_HORAS debe ser mayor que cero.".into(),
                    ));
                }
                horas
            }
            _ => 168,
        };

        let admin_usuario =
            leer_cadena_no_vacia("NEXO_ADMIN_USUARIO").unwrap_or_else(|| "admin".into());
        let admin_contrasena = leer_cadena_no_vacia("NEXO_ADMIN_CONTRASENA");
        let admin_nombre =
            leer_cadena_no_vacia("NEXO_ADMIN_NOMBRE").unwrap_or_else(|| "Administrador".into());
        let clave_oficina = leer_cadena_no_vacia("NEXO_CLAVE_OFICINA");

        let adjuntos_publicos = env::var("NEXO_ADJUNTOS_PUBLICOS")
            .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "si"))
            .unwrap_or(false);

        let cors_origenes = env::var("NEXO_CORS_ORIGENES")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        Ok(Self {
            host,
            puerto,
            ruta_bd,
            ruta_adjuntos,
            jwt_secreto,
            jwt_horas,
            admin_usuario,
            admin_contrasena,
            admin_nombre,
            clave_oficina,
            adjuntos_publicos,
            cors_origenes,
        })
    }
}

fn leer_cadena_no_vacia(clave: &str) -> Option<String> {
    env::var(clave)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}
