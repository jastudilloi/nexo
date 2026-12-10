//! Gestión del catálogo de aplicaciones en producción visible para la oficina.

use chrono::Utc;
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use nexo_compartido::proyecto::{
    validar_nombre_proyecto, validar_repositorio_github, AppProduccion, SincronizarAppProduccionDto,
};
use sqlx::{FromRow, SqlitePool};

#[derive(Debug, FromRow)]
struct FilaAppProduccion {
    clave_sync: String,
    nombre: String,
    descripcion: String,
    version: String,
    url_produccion: String,
    repositorio_github: String,
    activa: i64,
    tickets_abiertos: i64,
    actualizado_en: String,
}

impl From<FilaAppProduccion> for AppProduccion {
    fn from(fila: FilaAppProduccion) -> Self {
        Self {
            clave_sync: fila.clave_sync,
            nombre: fila.nombre,
            descripcion: fila.descripcion,
            version: fila.version,
            url_produccion: fila.url_produccion,
            repositorio_github: fila.repositorio_github,
            activa: fila.activa != 0,
            tickets_abiertos: fila.tickets_abiertos,
            actualizado_en: fila.actualizado_en,
        }
    }
}

/// Lista las aplicaciones actualmente activas en producción junto con sus tickets abiertos.
pub async fn listar_apps_activas(bd: &SqlitePool) -> ResultadoDominio<Vec<AppProduccion>> {
    let filas = sqlx::query_as::<_, FilaAppProduccion>(
        "SELECT
            a.clave_sync,
            a.nombre,
            a.descripcion,
            a.version,
            a.url_produccion,
            a.repositorio_github,
            a.activa,
            (
                SELECT COUNT(*) FROM tickets t
                WHERE t.app_clave_sync = a.clave_sync
                  AND t.estado NOT IN ('resuelto', 'rechazado')
            ) AS tickets_abiertos,
            a.actualizado_en
         FROM apps_produccion a
         WHERE a.activa = 1
         ORDER BY a.nombre COLLATE NOCASE ASC",
    )
    .fetch_all(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al listar aplicaciones: {e}")))?;

    Ok(filas.into_iter().map(AppProduccion::from).collect())
}

/// Obtiene una aplicación por su `clave_sync` (esté activa o retirada).
pub async fn obtener_app_por_clave(
    bd: &SqlitePool,
    clave_sync: &str,
) -> ResultadoDominio<Option<AppProduccion>> {
    let fila = sqlx::query_as::<_, FilaAppProduccion>(
        "SELECT
            a.clave_sync,
            a.nombre,
            a.descripcion,
            a.version,
            a.url_produccion,
            a.repositorio_github,
            a.activa,
            (
                SELECT COUNT(*) FROM tickets t
                WHERE t.app_clave_sync = a.clave_sync
                  AND t.estado NOT IN ('resuelto', 'rechazado')
            ) AS tickets_abiertos,
            a.actualizado_en
         FROM apps_produccion a
         WHERE a.clave_sync = ?",
    )
    .bind(clave_sync.trim())
    .fetch_optional(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al consultar aplicación: {e}")))?;

    Ok(fila.map(AppProduccion::from))
}

/// Crea o actualiza una aplicación en producción sincronizada desde `Nexo.exe`.
pub async fn sincronizar_app(
    bd: &SqlitePool,
    clave_sync: &str,
    dto: &SincronizarAppProduccionDto,
) -> ResultadoDominio<AppProduccion> {
    let clave = clave_sync.trim();
    if clave.is_empty() || clave.chars().count() > 100 {
        return Err(ErrorDominio::Validacion(
            "La clave de sincronización de la aplicación no es válida.".into(),
        ));
    }

    let nombre = validar_nombre_proyecto(&dto.nombre)?;
    let repo_github = validar_repositorio_github(&dto.repositorio_github)?;
    let version = if dto.version.trim().is_empty() {
        "v0.1.0".to_string()
    } else {
        dto.version.trim().to_string()
    };
    let ahora = Utc::now().to_rfc3339();
    let activa = if dto.activa { 1 } else { 0 };

    sqlx::query(
        "INSERT INTO apps_produccion (
            clave_sync, nombre, descripcion, version, url_produccion, repositorio_github, activa, actualizado_en
         ) VALUES (?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT(clave_sync) DO UPDATE SET
            nombre = excluded.nombre,
            descripcion = excluded.descripcion,
            version = excluded.version,
            url_produccion = excluded.url_produccion,
            repositorio_github = excluded.repositorio_github,
            activa = excluded.activa,
            actualizado_en = excluded.actualizado_en",
    )
    .bind(clave)
    .bind(nombre)
    .bind(dto.descripcion.trim())
    .bind(version)
    .bind(dto.url_produccion.trim())
    .bind(repo_github)
    .bind(activa)
    .bind(ahora)
    .execute(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al sincronizar aplicación: {e}")))?;

    obtener_app_por_clave(bd, clave)
        .await?
        .ok_or_else(|| ErrorDominio::Interno("No se pudo leer la aplicación sincronizada.".into()))
}

/// Retira una aplicación del catálogo activo de oficina preservando sus tickets históricos.
pub async fn desactivar_app(bd: &SqlitePool, clave_sync: &str) -> ResultadoDominio<bool> {
    let ahora = Utc::now().to_rfc3339();
    let res = sqlx::query(
        "UPDATE apps_produccion SET activa = 0, actualizado_en = ? WHERE clave_sync = ?",
    )
    .bind(ahora)
    .bind(clave_sync.trim())
    .execute(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al desactivar aplicación: {e}")))?;

    Ok(res.rows_affected() > 0)
}
