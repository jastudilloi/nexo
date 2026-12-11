//! Persistencia local de notas técnicas por proyecto.

use chrono::Utc;
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use nexo_compartido::nota::{
    validar_contenido_nota, ActualizarNotaDto, CrearNotaDto, Nota, TipoNota,
};
use sqlx::{FromRow, SqlitePool};
use std::str::FromStr;

#[derive(Debug, FromRow)]
struct FilaNota {
    id: i64,
    proyecto_id: i64,
    contenido: String,
    tipo: String,
    completada: i64,
    release_id: Option<i64>,
    ticket_remoto_id: Option<i64>,
    fecha_limite: Option<String>,
    creado_en: String,
}

impl TryFrom<FilaNota> for Nota {
    type Error = ErrorDominio;

    fn try_from(f: FilaNota) -> Result<Self, Self::Error> {
        Ok(Self {
            id: f.id,
            proyecto_id: f.proyecto_id,
            contenido: f.contenido,
            tipo: TipoNota::from_str(&f.tipo)?,
            completada: f.completada != 0,
            release_id: f.release_id,
            ticket_remoto_id: f.ticket_remoto_id,
            fecha_limite: f.fecha_limite,
            creado_en: f.creado_en,
        })
    }
}

/// Lista todas las notas de un proyecto (pendientes primero, más recientes arriba).
pub async fn listar_notas_proyecto(
    bd: &SqlitePool,
    proyecto_id: i64,
) -> ResultadoDominio<Vec<Nota>> {
    let filas = sqlx::query_as::<_, FilaNota>(
        "SELECT id, proyecto_id, contenido, tipo, completada, release_id, ticket_remoto_id, fecha_limite, creado_en
         FROM notas
         WHERE proyecto_id = ?
         ORDER BY completada ASC, creado_en DESC, id DESC",
    )
    .bind(proyecto_id)
    .fetch_all(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al listar notas: {e}")))?;

    filas.into_iter().map(Nota::try_from).collect()
}

/// Crea una nota asociada a un proyecto y actualiza `actualizado_en` del proyecto.
pub async fn crear_nota(
    bd: &SqlitePool,
    proyecto_id: i64,
    dto: &CrearNotaDto,
) -> ResultadoDominio<Nota> {
    let contenido = validar_contenido_nota(&dto.contenido)?;
    let fecha_limite = dto
        .fecha_limite
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let ahora = Utc::now().to_rfc3339();

    let existe: Option<i64> = sqlx::query_scalar("SELECT id FROM proyectos WHERE id = ?")
        .bind(proyecto_id)
        .fetch_optional(bd)
        .await
        .map_err(|e| ErrorDominio::Interno(format!("Error al verificar proyecto: {e}")))?;
    if existe.is_none() {
        return Err(ErrorDominio::NoEncontrado("Proyecto no encontrado.".into()));
    }

    let res = sqlx::query(
        "INSERT INTO notas (proyecto_id, contenido, tipo, completada, ticket_remoto_id, fecha_limite, creado_en)
         VALUES (?, ?, ?, 0, ?, ?, ?)",
    )
    .bind(proyecto_id)
    .bind(contenido)
    .bind(dto.tipo.como_str())
    .bind(dto.ticket_remoto_id)
    .bind(fecha_limite)
    .bind(&ahora)
    .execute(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("No se pudo crear la nota: {e}")))?;

    let _ = sqlx::query("UPDATE proyectos SET actualizado_en = ? WHERE id = ?")
        .bind(&ahora)
        .bind(proyecto_id)
        .execute(bd)
        .await;

    obtener_nota(bd, res.last_insert_rowid())
        .await?
        .ok_or_else(|| ErrorDominio::Interno("No se pudo recuperar la nota creada.".into()))
}

/// Obtiene una nota específica por ID.
pub async fn obtener_nota(bd: &SqlitePool, id: i64) -> ResultadoDominio<Option<Nota>> {
    let fila = sqlx::query_as::<_, FilaNota>(
        "SELECT id, proyecto_id, contenido, tipo, completada, release_id, ticket_remoto_id, fecha_limite, creado_en
         FROM notas WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al obtener nota: {e}")))?;

    fila.map(Nota::try_from).transpose()
}

/// Edita contenido, tipo, estado completado o fecha límite de una nota.
pub async fn actualizar_nota(
    bd: &SqlitePool,
    id: i64,
    dto: &ActualizarNotaDto,
) -> ResultadoDominio<Nota> {
    let actual = obtener_nota(bd, id)
        .await?
        .ok_or_else(|| ErrorDominio::NoEncontrado("Nota no encontrada.".into()))?;

    let contenido = match &dto.contenido {
        Some(c) => validar_contenido_nota(c)?,
        None => actual.contenido.clone(),
    };
    let tipo = dto.tipo.unwrap_or(actual.tipo);
    let completada = dto.completada.unwrap_or(actual.completada);
    let fecha_limite = match &dto.fecha_limite {
        Some(opt) => opt
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        None => actual.fecha_limite.clone(),
    };

    sqlx::query(
        "UPDATE notas SET contenido = ?, tipo = ?, completada = ?, fecha_limite = ? WHERE id = ?",
    )
    .bind(contenido)
    .bind(tipo.como_str())
    .bind(if completada { 1 } else { 0 })
    .bind(fecha_limite)
    .bind(id)
    .execute(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al actualizar nota: {e}")))?;

    obtener_nota(bd, id)
        .await?
        .ok_or_else(|| ErrorDominio::Interno("Nota actualizada no encontrada.".into()))
}

/// Elimina una nota por ID.
pub async fn eliminar_nota(bd: &SqlitePool, id: i64) -> ResultadoDominio<()> {
    let res = sqlx::query("DELETE FROM notas WHERE id = ?")
        .bind(id)
        .execute(bd)
        .await
        .map_err(|e| ErrorDominio::Interno(format!("Error al eliminar nota: {e}")))?;

    if res.rows_affected() == 0 {
        return Err(ErrorDominio::NoEncontrado("Nota no encontrada.".into()));
    }
    Ok(())
}
