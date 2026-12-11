//! Consultas agregadas para el tablero principal Bento de `Nexo.exe`.

use crate::bd::{cache_tickets, proyectos};
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use nexo_compartido::nota::TipoNota;
use nexo_compartido::proyecto::Proyecto;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};
use std::collections::HashMap;
use std::str::FromStr;

/// Resumen de conteos de proyectos y notas activas.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EstadisticasTablero {
    pub total_proyectos: i64,
    pub por_estado: HashMap<String, i64>,
    pub total_notas: i64,
    pub notas_completadas: i64,
    pub tasa_completado: i64,
}

/// Fecha límite próxima procedente de un proyecto activo o una nota pendiente.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementoFechaLimite {
    pub clase: String,
    pub id: i64,
    pub proyecto_id: i64,
    pub nombre_proyecto: String,
    pub titulo: String,
    pub fecha_limite: String,
    pub meta: String,
}

/// Nota pendiente sin revisar durante al menos 7 días.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotaAntigua {
    pub id: i64,
    pub proyecto_id: i64,
    pub nombre_proyecto: String,
    pub contenido: String,
    pub tipo: TipoNota,
    pub fecha_limite: Option<String>,
    pub creado_en: String,
    pub dias_antiguedad: i64,
}

/// Última actualización documentada mostrada en el tablero.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseReciente {
    pub id: i64,
    pub proyecto_id: i64,
    pub nombre_proyecto: String,
    pub version: String,
    pub titulo: String,
    pub creado_en: String,
}

/// Resumen rápido de tickets de oficina para el widget del tablero.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ResumenTicketsTablero {
    pub nuevos: i64,
    pub en_revision: i64,
    pub en_progreso: i64,
    pub total_abiertos: i64,
}

/// Respuesta consolidada del tablero principal.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatosTablero {
    pub estadisticas: EstadisticasTablero,
    pub fechas_limite: Vec<ElementoFechaLimite>,
    pub notas_antiguas: Vec<NotaAntigua>,
    pub releases_recientes: Vec<ReleaseReciente>,
    pub proyectos_recientes: Vec<Proyecto>,
    pub resumen_tickets: ResumenTicketsTablero,
}

#[derive(Debug, FromRow)]
struct FilaConteoEstado {
    estado: String,
    cantidad: i64,
}

#[derive(Debug, FromRow)]
struct FilaEstadisticaNotas {
    total: i64,
    completadas: i64,
}

#[derive(Debug, FromRow)]
struct FilaFechaLimite {
    clase: String,
    id: i64,
    proyecto_id: i64,
    nombre_proyecto: String,
    titulo: String,
    fecha_limite: String,
    meta: String,
}

#[derive(Debug, FromRow)]
struct FilaNotaAntigua {
    id: i64,
    proyecto_id: i64,
    nombre_proyecto: String,
    contenido: String,
    tipo: String,
    fecha_limite: Option<String>,
    creado_en: String,
    dias_antiguedad: i64,
}

#[derive(Debug, FromRow)]
struct FilaReleaseReciente {
    id: i64,
    proyecto_id: i64,
    nombre_proyecto: String,
    version: String,
    titulo: String,
    creado_en: String,
}

/// Construye todas las métricas, fechas límite, backlog y resumen de tickets para el tablero.
pub async fn obtener_datos_tablero(bd: &SqlitePool) -> ResultadoDominio<DatosTablero> {
    let conteos_estado = sqlx::query_as::<_, FilaConteoEstado>(
        "SELECT estado, COUNT(*) AS cantidad FROM proyectos GROUP BY estado",
    )
    .fetch_all(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al agrupar estados de proyectos: {e}")))?;

    let mut por_estado = HashMap::from([
        ("produccion".to_string(), 0),
        ("pruebas".to_string(), 0),
        ("mantenimiento".to_string(), 0),
        ("finalizado".to_string(), 0),
        ("cancelado".to_string(), 0),
    ]);
    let mut total_proyectos = 0;
    for fila in conteos_estado {
        por_estado.insert(fila.estado, fila.cantidad);
        total_proyectos += fila.cantidad;
    }

    let stats_notas = sqlx::query_as::<_, FilaEstadisticaNotas>(
        "SELECT
            COUNT(*) AS total,
            COALESCE(SUM(CASE WHEN n.completada = 1 THEN 1 ELSE 0 END), 0) AS completadas
         FROM notas n
         JOIN proyectos p ON p.id = n.proyecto_id
         WHERE p.estado != 'cancelado'",
    )
    .fetch_one(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al calcular progreso de notas: {e}")))?;

    let tasa_completado = if stats_notas.total > 0 {
        ((stats_notas.completadas as f64 / stats_notas.total as f64) * 100.0).round() as i64
    } else {
        0
    };

    let fechas_proyectos = sqlx::query_as::<_, FilaFechaLimite>(
        "SELECT
            'proyecto' AS clase,
            id,
            id AS proyecto_id,
            nombre AS nombre_proyecto,
            nombre AS titulo,
            fecha_limite,
            estado AS meta
         FROM proyectos
         WHERE fecha_limite IS NOT NULL AND TRIM(fecha_limite) != ''
           AND estado NOT IN ('finalizado', 'cancelado')",
    )
    .fetch_all(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al leer fechas de proyectos: {e}")))?;

    let fechas_notas = sqlx::query_as::<_, FilaFechaLimite>(
        "SELECT
            'nota' AS clase,
            n.id,
            n.proyecto_id,
            p.nombre AS nombre_proyecto,
            n.contenido AS titulo,
            n.fecha_limite,
            n.tipo AS meta
         FROM notas n
         JOIN proyectos p ON p.id = n.proyecto_id
         WHERE n.fecha_limite IS NOT NULL AND TRIM(n.fecha_limite) != ''
           AND n.completada = 0
           AND p.estado != 'cancelado'",
    )
    .fetch_all(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al leer fechas de notas: {e}")))?;

    let mut fechas_limite: Vec<ElementoFechaLimite> = fechas_proyectos
        .into_iter()
        .chain(fechas_notas)
        .map(|f| ElementoFechaLimite {
            clase: f.clase,
            id: f.id,
            proyecto_id: f.proyecto_id,
            nombre_proyecto: f.nombre_proyecto,
            titulo: f.titulo,
            fecha_limite: f.fecha_limite,
            meta: f.meta,
        })
        .collect();
    fechas_limite.sort_by(|a, b| a.fecha_limite.cmp(&b.fecha_limite));

    let antiguas_raw = sqlx::query_as::<_, FilaNotaAntigua>(
        "SELECT
            n.id,
            n.proyecto_id,
            p.nombre AS nombre_proyecto,
            n.contenido,
            n.tipo,
            n.fecha_limite,
            n.creado_en,
            CAST(julianday('now') - julianday(n.creado_en) AS INTEGER) AS dias_antiguedad
         FROM notas n
         JOIN proyectos p ON p.id = n.proyecto_id
         WHERE n.completada = 0
           AND p.estado NOT IN ('finalizado', 'cancelado')
           AND (julianday('now') - julianday(n.creado_en)) >= 7
         ORDER BY n.creado_en ASC
         LIMIT 6",
    )
    .fetch_all(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al leer notas antiguas: {e}")))?;

    let mut notas_antiguas = Vec::with_capacity(antiguas_raw.len());
    for f in antiguas_raw {
        notas_antiguas.push(NotaAntigua {
            id: f.id,
            proyecto_id: f.proyecto_id,
            nombre_proyecto: f.nombre_proyecto,
            contenido: f.contenido,
            tipo: TipoNota::from_str(&f.tipo)?,
            fecha_limite: f.fecha_limite,
            creado_en: f.creado_en,
            dias_antiguedad: f.dias_antiguedad,
        });
    }

    let releases_raw = sqlx::query_as::<_, FilaReleaseReciente>(
        "SELECT
            r.id,
            r.proyecto_id,
            p.nombre AS nombre_proyecto,
            r.version,
            r.titulo,
            r.creado_en
         FROM releases r
         JOIN proyectos p ON p.id = r.proyecto_id
         ORDER BY r.creado_en DESC, r.id DESC
         LIMIT 5",
    )
    .fetch_all(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al leer releases recientes: {e}")))?;

    let releases_recientes = releases_raw
        .into_iter()
        .map(|r| ReleaseReciente {
            id: r.id,
            proyecto_id: r.proyecto_id,
            nombre_proyecto: r.nombre_proyecto,
            version: r.version,
            titulo: r.titulo,
            creado_en: r.creado_en,
        })
        .collect();

    let proyectos_recientes: Vec<Proyecto> = proyectos::listar_proyectos(bd)
        .await?
        .into_iter()
        .filter(|p| p.estado != nexo_compartido::proyecto::EstadoProyecto::Cancelado)
        .take(4)
        .collect();

    let resumen_tickets = cache_tickets::obtener_resumen_tablero(bd).await?;

    Ok(DatosTablero {
        estadisticas: EstadisticasTablero {
            total_proyectos,
            por_estado,
            total_notas: stats_notas.total,
            notas_completadas: stats_notas.completadas,
            tasa_completado,
        },
        fechas_limite,
        notas_antiguas,
        releases_recientes,
        proyectos_recientes,
        resumen_tickets,
    })
}
