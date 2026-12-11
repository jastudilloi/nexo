//! Estado compartido de `Nexo.exe`, base SQLite local y sesión opcional en la VPS.

use crate::bd::ajustes;
use nexo_compartido::autenticacion::UsuarioPublico;
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::SqlitePool;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;

/// Sesión activa en la VPS (mantenida en memoria, nunca bloquea el trabajo offline).
#[derive(Debug, Clone, Default)]
pub struct SesionVpsMemoria {
    pub token: Option<String>,
    pub usuario: Option<UsuarioPublico>,
    pub url_conectada: Option<String>,
}

/// Estado global inyectado en los comandos Tauri de `nexo-dev`.
#[derive(Clone)]
pub struct EstadoLocal {
    pub bd: SqlitePool,
    pub ruta_datos: PathBuf,
    pub http: reqwest::Client,
    pub sesion_vps: Arc<RwLock<SesionVpsMemoria>>,
}

/// Resuelve la carpeta de datos persistentes del usuario (`%APPDATA%\Nexo` en Windows).
pub fn obtener_directorio_datos_usuario() -> PathBuf {
    if let Ok(personalizado) = std::env::var("NEXO_RUTA_DATOS") {
        let limpio = personalizado.trim();
        if !limpio.is_empty() {
            return PathBuf::from(limpio);
        }
    }

    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Nexo")
}

/// Inicializa SQLite WAL local, migraciones y cliente HTTP sin bloquear si la VPS no existe.
pub async fn inicializar_estado_en_ruta(ruta_datos: &Path) -> ResultadoDominio<EstadoLocal> {
    tokio::fs::create_dir_all(ruta_datos).await.map_err(|e| {
        ErrorDominio::Interno(format!(
            "No se pudo preparar la carpeta de datos de Nexo: {e}"
        ))
    })?;

    let ruta_bd = ruta_datos.join("nexo.db");
    let opciones = SqliteConnectOptions::new()
        .filename(&ruta_bd)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5));

    let bd = SqlitePoolOptions::new()
        .max_connections(6)
        .connect_with(opciones)
        .await
        .map_err(|e| ErrorDominio::Interno(format!("No se pudo abrir la BD local: {e}")))?;

    sqlx::migrate!("./migraciones")
        .run(&bd)
        .await
        .map_err(|e| ErrorDominio::Interno(format!("Error al migrar BD local: {e}")))?;

    // Garantizar que exista ajustes.json inicial en disco
    let _ = ajustes::asegurar_archivo_ajustes_visuales(ruta_datos);

    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent("Nexo-Desktop/0.1.0")
        .build()
        .map_err(|e| ErrorDominio::Interno(format!("No se pudo crear cliente HTTP: {e}")))?;

    Ok(EstadoLocal {
        bd,
        ruta_datos: ruta_datos.to_path_buf(),
        http,
        sesion_vps: Arc::new(RwLock::new(SesionVpsMemoria::default())),
    })
}
