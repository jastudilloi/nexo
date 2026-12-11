//! Persistencia de la configuración de conexión de `Nexo Oficina.exe`.

use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Configuración persistida localmente en `%APPDATA%\NexoOficina\config.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigOficina {
    #[serde(default)]
    pub url_servidor: String,
    #[serde(default)]
    pub ultimo_usuario: String,
    #[serde(default)]
    pub ultimo_nombre: String,
    #[serde(default)]
    pub ultima_area: String,
}

/// Resuelve la carpeta persistente de datos para `Nexo Oficina.exe`.
pub fn obtener_directorio_datos_oficina() -> PathBuf {
    if let Ok(personalizado) = std::env::var("NEXO_OFICINA_RUTA_DATOS") {
        let limpio = personalizado.trim();
        if !limpio.is_empty() {
            return PathBuf::from(limpio);
        }
    }

    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("NexoOficina")
}

/// Localiza un posible archivo `config-oficina.json` junto al ejecutable para despliegue listo.
pub fn ruta_preconfig_junto_al_exe() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|dir| dir.join("config-oficina.json")))
}

/// Carga `config.json` desde `ruta_datos`, usando `ruta_preconfig` si `url_servidor` está vacía.
pub fn cargar_config_oficina(ruta_datos: &Path, ruta_preconfig: Option<&Path>) -> ConfigOficina {
    let mut cfg = std::fs::read_to_string(ruta_datos.join("config.json"))
        .ok()
        .and_then(|txt| serde_json::from_str::<ConfigOficina>(&txt).ok())
        .unwrap_or_default();

    if cfg.url_servidor.trim().is_empty() {
        if let Some(pre) = ruta_preconfig {
            if let Ok(txt) = std::fs::read_to_string(pre) {
                if let Ok(pre_cfg) = serde_json::from_str::<ConfigOficina>(&txt) {
                    if !pre_cfg.url_servidor.trim().is_empty() {
                        cfg.url_servidor = normalizar_url(&pre_cfg.url_servidor);
                        if cfg.ultimo_usuario.is_empty() {
                            cfg.ultimo_usuario = pre_cfg.ultimo_usuario;
                        }
                        if cfg.ultimo_nombre.is_empty() {
                            cfg.ultimo_nombre = pre_cfg.ultimo_nombre;
                        }
                        if cfg.ultima_area.is_empty() {
                            cfg.ultima_area = pre_cfg.ultima_area;
                        }
                    }
                }
            }
        }
    } else {
        cfg.url_servidor = normalizar_url(&cfg.url_servidor);
    }

    cfg
}

/// Guarda `config.json` en `ruta_datos`.
pub fn guardar_config_oficina(
    ruta_datos: &Path,
    cfg: &ConfigOficina,
) -> ResultadoDominio<ConfigOficina> {
    std::fs::create_dir_all(ruta_datos).map_err(|e| {
        ErrorDominio::Interno(format!("No se pudo crear la carpeta de configuración: {e}"))
    })?;

    let limpia = ConfigOficina {
        url_servidor: normalizar_url(&cfg.url_servidor),
        ultimo_usuario: cfg.ultimo_usuario.trim().to_string(),
        ultimo_nombre: cfg.ultimo_nombre.trim().to_string(),
        ultima_area: cfg.ultima_area.trim().to_string(),
    };

    let json = serde_json::to_string_pretty(&limpia).map_err(|e| {
        ErrorDominio::Interno(format!("No se pudo serializar la configuración: {e}"))
    })?;
    std::fs::write(ruta_datos.join("config.json"), json)
        .map_err(|e| ErrorDominio::Interno(format!("No se pudo guardar config.json: {e}")))?;

    Ok(limpia)
}

fn normalizar_url(url: &str) -> String {
    url.trim().trim_end_matches('/').to_string()
}
