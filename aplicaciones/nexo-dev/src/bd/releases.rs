//! Persistencia local de releases documentadas y agrupación de notas completadas.

use chrono::Utc;
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use nexo_compartido::nota::TipoNota;
use nexo_compartido::release::{CrearReleaseDto, NotaRelease, Release};
use sqlx::{FromRow, SqlitePool};
use std::str::FromStr;

#[derive(Debug, FromRow)]
struct FilaRelease {
    id: i64,
    proyecto_id: i64,
    version: String,
    titulo: String,
    resumen: String,
    creado_en: String,
}

#[derive(Debug, FromRow)]
struct FilaNotaRelease {
    id: i64,
    contenido: String,
    tipo: String,
}

/// Lista las releases documentadas de un proyecto junto con sus notas agrupadas.
pub async fn listar_releases(bd: &SqlitePool, proyecto_id: i64) -> ResultadoDominio<Vec<Release>> {
    let filas = sqlx::query_as::<_, FilaRelease>(
        "SELECT id, proyecto_id, version, titulo, resumen, creado_en
         FROM releases
         WHERE proyecto_id = ?
         ORDER BY creado_en DESC, id DESC",
    )
    .bind(proyecto_id)
    .fetch_all(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al listar releases: {e}")))?;

    let mut resultado = Vec::with_capacity(filas.len());
    for fila in filas {
        let notas_raw = sqlx::query_as::<_, FilaNotaRelease>(
            "SELECT id, contenido, tipo FROM notas WHERE release_id = ? ORDER BY id ASC",
        )
        .bind(fila.id)
        .fetch_all(bd)
        .await
        .map_err(|e| ErrorDominio::Interno(format!("Error al cargar notas de release: {e}")))?;

        let mut notas = Vec::with_capacity(notas_raw.len());
        for nr in notas_raw {
            notas.push(NotaRelease {
                id: nr.id,
                contenido: nr.contenido,
                tipo: TipoNota::from_str(&nr.tipo)?,
            });
        }

        resultado.push(Release {
            id: fila.id,
            proyecto_id: fila.proyecto_id,
            version: fila.version,
            titulo: fila.titulo,
            resumen: fila.resumen,
            creado_en: fila.creado_en,
            notas,
        });
    }

    Ok(resultado)
}

/// Crea una release, vincula notas completadas sin release y actualiza la versión del proyecto.
pub async fn crear_release_transaccion(
    bd: &SqlitePool,
    proyecto_id: i64,
    dto: &CrearReleaseDto,
) -> ResultadoDominio<Release> {
    let version = dto.version.trim();
    if version.is_empty() {
        return Err(ErrorDominio::Validacion(
            "La versión de la release es obligatoria.".into(),
        ));
    }

    let mut tx = bd
        .begin()
        .await
        .map_err(|e| ErrorDominio::Interno(format!("Error al iniciar transacción: {e}")))?;

    let ahora = Utc::now().to_rfc3339();
    let res = sqlx::query(
        "INSERT INTO releases (proyecto_id, version, titulo, resumen, creado_en)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(proyecto_id)
    .bind(version)
    .bind(dto.titulo.trim())
    .bind(dto.resumen.trim())
    .bind(&ahora)
    .execute(&mut *tx)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("No se pudo registrar la release: {e}")))?;

    let release_id = res.last_insert_rowid();

    sqlx::query(
        "UPDATE notas SET release_id = ? WHERE proyecto_id = ? AND completada = 1 AND release_id IS NULL",
    )
    .bind(release_id)
    .bind(proyecto_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al agrupar notas en release: {e}")))?;

    sqlx::query(
        "UPDATE proyectos
         SET version = ?,
             pendiente_sync = CASE
                 WHEN publicar_en_oficina = 1 AND estado = 'produccion' THEN 1
                 ELSE pendiente_sync
             END,
             actualizado_en = ?
         WHERE id = ?",
    )
    .bind(version)
    .bind(&ahora)
    .bind(proyecto_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al actualizar versión de proyecto: {e}")))?;

    tx.commit()
        .await
        .map_err(|e| ErrorDominio::Interno(format!("Error al confirmar release: {e}")))?;

    let lista = listar_releases(bd, proyecto_id).await?;
    lista
        .into_iter()
        .find(|r| r.id == release_id)
        .ok_or_else(|| ErrorDominio::Interno("Release creada no encontrada.".into()))
}
