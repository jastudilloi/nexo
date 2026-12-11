//! Estado en memoria de `Nexo Oficina.exe` (sesión actual y cliente HTTP).

use nexo_compartido::autenticacion::UsuarioPublico;
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;

/// Sesión autenticada del usuario de oficina hacia la VPS.
#[derive(Debug, Clone, Default)]
pub struct SesionOficina {
    pub token: Option<String>,
    pub usuario: Option<UsuarioPublico>,
    pub url_servidor: Option<String>,
}

/// Estado compartido por todos los comandos Tauri de `nexo-oficina`.
#[derive(Clone)]
pub struct EstadoOficina {
    pub ruta_datos: PathBuf,
    pub http: reqwest::Client,
    pub sesion: Arc<RwLock<SesionOficina>>,
}

/// Inicializa el directorio de configuración y el cliente HTTP con timeouts cortos.
pub fn inicializar_estado_oficina(ruta_datos: &Path) -> ResultadoDominio<EstadoOficina> {
    std::fs::create_dir_all(ruta_datos)
        .map_err(|e| ErrorDominio::Interno(format!("No se pudo preparar carpeta de datos: {e}")))?;

    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent("Nexo-Oficina/0.1.0")
        .build()
        .map_err(|e| ErrorDominio::Interno(format!("No se pudo inicializar cliente HTTP: {e}")))?;

    Ok(EstadoOficina {
        ruta_datos: ruta_datos.to_path_buf(),
        http,
        sesion: Arc::new(RwLock::new(SesionOficina::default())),
    })
}
