//! Persistencia local de eventos personalizados del calendario.

use chrono::Utc;
use nexo_compartido::calendario::{
    validar_fecha_iso, ActualizarEventoCalendarioDto, CategoriaEvento, CrearEventoCalendarioDto,
    EventoCalendario,
};
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use sqlx::{FromRow, SqlitePool};
use std::str::FromStr;

#[derive(Debug, FromRow)]
struct FilaEvento {
    id: i64,
    titulo: String,
    fecha_evento: String,
    categoria: String,
    color: String,
    notas: String,
    proyecto_id: Option<i64>,
    nombre_proyecto: Option<String>,
    completado: i64,
    creado_en: String,
}

impl TryFrom<FilaEvento> for EventoCalendario {
    type Error = ErrorDominio;

    fn try_from(f: FilaEvento) -> Result<Self, Self::Error> {
        Ok(Self {
            id: f.id,
            titulo: f.titulo,
            fecha_evento: f.fecha_evento,
            categoria: CategoriaEvento::from_str(&f.categoria)?,
            color: f.color,
            notas: f.notas,
            proyecto_id: f.proyecto_id,
            nombre_proyecto: f.nombre_proyecto,
            completado: f.completado != 0,
            creado_en: f.creado_en,
        })
    }
}

/// Lista todos los eventos del calendario ordenados por completado y fecha ascendente.
pub async fn listar_eventos(bd: &SqlitePool) -> ResultadoDominio<Vec<EventoCalendario>> {
    let filas = sqlx::query_as::<_, FilaEvento>(
        "SELECT ce.*, p.nombre AS nombre_proyecto
         FROM eventos_calendario ce
         LEFT JOIN proyectos p ON p.id = ce.proyecto_id
         ORDER BY ce.completado ASC, ce.fecha_evento ASC, ce.id ASC",
    )
    .fetch_all(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al listar eventos: {e}")))?;

    filas.into_iter().map(EventoCalendario::try_from).collect()
}

/// Obtiene un evento de calendario por su ID.
pub async fn obtener_evento(
    bd: &SqlitePool,
    id: i64,
) -> ResultadoDominio<Option<EventoCalendario>> {
    let fila = sqlx::query_as::<_, FilaEvento>(
        "SELECT ce.*, p.nombre AS nombre_proyecto
         FROM eventos_calendario ce
         LEFT JOIN proyectos p ON p.id = ce.proyecto_id
         WHERE ce.id = ?",
    )
    .bind(id)
    .fetch_optional(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al consultar evento: {e}")))?;

    fila.map(EventoCalendario::try_from).transpose()
}

/// Crea un evento personalizado en el calendario.
pub async fn crear_evento(
    bd: &SqlitePool,
    dto: &CrearEventoCalendarioDto,
) -> ResultadoDominio<EventoCalendario> {
    let titulo = dto.titulo.trim();
    if titulo.is_empty() {
        return Err(ErrorDominio::Validacion(
            "El título del evento es obligatorio.".into(),
        ));
    }

    let fecha_evento = validar_fecha_iso(&dto.fecha_evento)?;
    let color = if dto.color.trim().is_empty() {
        dto.categoria.color_por_defecto().to_string()
    } else {
        dto.color.trim().to_string()
    };
    let ahora = Utc::now().to_rfc3339();

    let res = sqlx::query(
        "INSERT INTO eventos_calendario (titulo, fecha_evento, categoria, color, notas, proyecto_id, completado, creado_en)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(titulo)
    .bind(fecha_limite_o_fecha(fecha_evento))
    .bind(dto.categoria.como_str())
    .bind(color)
    .bind(dto.notas.trim())
    .bind(dto.proyecto_id)
    .bind(if dto.completado { 1 } else { 0 })
    .bind(ahora)
    .execute(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al crear evento: {e}")))?;

    obtener_evento(bd, res.last_insert_rowid())
        .await?
        .ok_or_else(|| ErrorDominio::Interno("Evento creado no encontrado.".into()))
}

fn fecha_limite_o_fecha(f: String) -> String {
    f
}

/// Actualiza un evento personalizado existente.
pub async fn actualizar_evento(
    bd: &SqlitePool,
    id: i64,
    dto: &ActualizarEventoCalendarioDto,
) -> ResultadoDominio<EventoCalendario> {
    let actual = obtener_evento(bd, id)
        .await?
        .ok_or_else(|| ErrorDominio::NoEncontrado("Evento de calendario no encontrado.".into()))?;

    let titulo = match &dto.titulo {
        Some(t) => {
            let limpio = t.trim();
            if limpio.is_empty() {
                return Err(ErrorDominio::Validacion(
                    "El título del evento es obligatorio.".into(),
                ));
            }
            limpio.to_string()
        }
        None => actual.titulo.clone(),
    };
    let fecha_evento = match &dto.fecha_evento {
        Some(f) => validar_fecha_iso(f)?,
        None => actual.fecha_evento.clone(),
    };
    let categoria = dto.categoria.unwrap_or(actual.categoria);
    let color = match &dto.color {
        Some(c) if !c.trim().is_empty() => c.trim().to_string(),
        Some(_) => categoria.color_por_defecto().to_string(),
        None => {
            if actual.color.trim().is_empty() {
                categoria.color_por_defecto().to_string()
            } else {
                actual.color.clone()
            }
        }
    };
    let notas = dto
        .notas
        .as_deref()
        .map(|s| s.trim().to_string())
        .unwrap_or(actual.notas);
    let proyecto_id = dto.proyecto_id.unwrap_or(actual.proyecto_id);
    let completado = dto.completado.unwrap_or(actual.completado);

    sqlx::query(
        "UPDATE eventos_calendario
         SET titulo = ?, fecha_evento = ?, categoria = ?, color = ?, notas = ?, proyecto_id = ?, completado = ?
         WHERE id = ?",
    )
    .bind(titulo)
    .bind(fecha_evento)
    .bind(categoria.como_str())
    .bind(color)
    .bind(notas)
    .bind(proyecto_id)
    .bind(if completado { 1 } else { 0 })
    .bind(id)
    .execute(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al actualizar evento: {e}")))?;

    obtener_evento(bd, id)
        .await?
        .ok_or_else(|| ErrorDominio::Interno("Evento actualizado no encontrado.".into()))
}

/// Elimina un evento personalizado del calendario.
pub async fn eliminar_evento(bd: &SqlitePool, id: i64) -> ResultadoDominio<()> {
    let res = sqlx::query("DELETE FROM eventos_calendario WHERE id = ?")
        .bind(id)
        .execute(bd)
        .await
        .map_err(|e| ErrorDominio::Interno(format!("Error al eliminar evento: {e}")))?;

    if res.rows_affected() == 0 {
        return Err(ErrorDominio::NoEncontrado(
            "Evento de calendario no encontrado.".into(),
        ));
    }
    Ok(())
}
