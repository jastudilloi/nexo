//! Estado compartido de la aplicación y arranque de SQLite WAL + migraciones.

use crate::bd::usuarios;
use crate::configuracion::ConfiguracionServidor;
use crate::servicios::eventos_sse::BusEventos;
use crate::servicios::limitador::LimitadorTasa;
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::SqlitePool;
use std::sync::Arc;
use std::time::Duration;

/// Estado global compartido por todas las rutas HTTP de Axum.
#[derive(Clone)]
pub struct EstadoServidor {
    pub bd: SqlitePool,
    pub config: Arc<ConfiguracionServidor>,
    pub eventos: BusEventos,
    pub limitador_auth: LimitadorTasa,
}

/// Inicializa directorios de almacenamiento, SQLite WAL, migraciones y administrador inicial.
pub async fn inicializar_estado(config: ConfiguracionServidor) -> ResultadoDominio<EstadoServidor> {
    if let Some(padre) = config.ruta_bd.parent() {
        if !padre.as_os_str().is_empty() {
            tokio::fs::create_dir_all(padre).await.map_err(|e| {
                ErrorDominio::Interno(format!(
                    "No se pudo crear el directorio de base de datos: {e}"
                ))
            })?;
        }
    }

    tokio::fs::create_dir_all(&config.ruta_adjuntos)
        .await
        .map_err(|e| {
            ErrorDominio::Interno(format!(
                "No se pudo crear el directorio de capturas adjuntas: {e}"
            ))
        })?;

    let opciones = SqliteConnectOptions::new()
        .filename(&config.ruta_bd)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5));

    let bd = SqlitePoolOptions::new()
        .max_connections(8)
        .connect_with(opciones)
        .await
        .map_err(|e| ErrorDominio::Interno(format!("No se pudo abrir la base SQLite: {e}")))?;

    sqlx::migrate!("./migraciones")
        .run(&bd)
        .await
        .map_err(|e| ErrorDominio::Interno(format!("Error al ejecutar migraciones SQLite: {e}")))?;

    usuarios::asegurar_admin_inicial(
        &bd,
        &config.admin_usuario,
        &config.admin_nombre,
        config.admin_contrasena.as_deref(),
    )
    .await?;

    Ok(EstadoServidor {
        bd,
        config: Arc::new(config),
        eventos: BusEventos::nuevo(),
        limitador_auth: LimitadorTasa::nuevo(10, Duration::from_secs(60)),
    })
}
