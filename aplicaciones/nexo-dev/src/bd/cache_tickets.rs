//! Caché offline local de tickets de oficina recibidos desde la VPS.

use crate::bd::tablero::ResumenTicketsTablero;
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use nexo_compartido::ticket::{
    DetalleTicket, EstadoTicket, FiltrosTickets, PrioridadTicket, Ticket, TipoTicket,
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, QueryBuilder, Sqlite, SqlitePool};
use std::str::FromStr;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct DatosCacheExtra {
    #[serde(default)]
    app_nombre: String,
    #[serde(default)]
    app_version: String,
    #[serde(default)]
    repositorio_github: String,
    #[serde(default)]
    cantidad_adjuntos: i64,
    #[serde(default)]
    adjuntos: Vec<nexo_compartido::ticket::AdjuntoTicket>,
    #[serde(default)]
    comentarios: Vec<nexo_compartido::ticket::ComentarioTicket>,
}

#[derive(Debug, FromRow)]
struct FilaCacheTicket {
    id: i64,
    codigo: String,
    app_clave_sync: String,
    titulo: String,
    descripcion: String,
    tipo: String,
    prioridad: String,
    estado: String,
    reportado_por: String,
    area_oficina: String,
    github_issue_numero: Option<i64>,
    github_issue_url: Option<String>,
    datos_json: String,
    creado_en: String,
    actualizado_en: String,
}

impl TryFrom<FilaCacheTicket> for Ticket {
    type Error = ErrorDominio;

    fn try_from(f: FilaCacheTicket) -> Result<Self, Self::Error> {
        let extra: DatosCacheExtra = serde_json::from_str(&f.datos_json).unwrap_or_default();
        Ok(Self {
            id: f.id,
            codigo: f.codigo,
            app_clave_sync: f.app_clave_sync,
            app_nombre: extra.app_nombre,
            app_version: extra.app_version,
            repositorio_github: extra.repositorio_github,
            titulo: f.titulo,
            descripcion: f.descripcion,
            tipo: TipoTicket::from_str(&f.tipo)?,
            prioridad: PrioridadTicket::from_str(&f.prioridad)?,
            estado: EstadoTicket::from_str(&f.estado)?,
            reportado_por: f.reportado_por,
            area_oficina: f.area_oficina,
            github_issue_numero: f.github_issue_numero,
            github_issue_url: f.github_issue_url,
            cantidad_adjuntos: extra.cantidad_adjuntos,
            creado_en: f.creado_en,
            actualizado_en: f.actualizado_en,
        })
    }
}

/// Actualiza la caché local con la lista de tickets descargados desde la VPS.
pub async fn guardar_lista_tickets(bd: &SqlitePool, tickets: &[Ticket]) -> ResultadoDominio<()> {
    for t in tickets {
        let previo_extra: DatosCacheExtra =
            sqlx::query_scalar::<_, String>("SELECT datos_json FROM cache_tickets WHERE id = ?")
                .bind(t.id)
                .fetch_optional(bd)
                .await
                .ok()
                .flatten()
                .and_then(|raw| serde_json::from_str(&raw).ok())
                .unwrap_or_default();

        let extra = DatosCacheExtra {
            app_nombre: t.app_nombre.clone(),
            app_version: t.app_version.clone(),
            repositorio_github: t.repositorio_github.clone(),
            cantidad_adjuntos: t.cantidad_adjuntos,
            adjuntos: previo_extra.adjuntos,
            comentarios: previo_extra.comentarios,
        };
        upsert_ticket_cache(bd, t, &extra).await?;
    }
    Ok(())
}

/// Guarda el detalle completo (con adjuntos y comentarios) de un ticket en caché local.
pub async fn guardar_detalle_ticket(
    bd: &SqlitePool,
    detalle: &DetalleTicket,
) -> ResultadoDominio<()> {
    let extra = DatosCacheExtra {
        app_nombre: detalle.ticket.app_nombre.clone(),
        app_version: detalle.ticket.app_version.clone(),
        repositorio_github: detalle.ticket.repositorio_github.clone(),
        cantidad_adjuntos: detalle.adjuntos.len() as i64,
        adjuntos: detalle.adjuntos.clone(),
        comentarios: detalle.comentarios.clone(),
    };
    upsert_ticket_cache(bd, &detalle.ticket, &extra).await
}

async fn upsert_ticket_cache(
    bd: &SqlitePool,
    t: &Ticket,
    extra: &DatosCacheExtra,
) -> ResultadoDominio<()> {
    let datos_json = serde_json::to_string(extra).unwrap_or_else(|_| "{}".into());

    sqlx::query(
        "INSERT INTO cache_tickets (
            id, codigo, app_clave_sync, titulo, descripcion, tipo, prioridad, estado,
            reportado_por, area_oficina, github_issue_numero, github_issue_url,
            datos_json, creado_en, actualizado_en
         ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT(id) DO UPDATE SET
            codigo = excluded.codigo,
            app_clave_sync = excluded.app_clave_sync,
            titulo = excluded.titulo,
            descripcion = excluded.descripcion,
            tipo = excluded.tipo,
            prioridad = excluded.prioridad,
            estado = excluded.estado,
            reportado_por = excluded.reportado_por,
            area_oficina = excluded.area_oficina,
            github_issue_numero = excluded.github_issue_numero,
            github_issue_url = excluded.github_issue_url,
            datos_json = excluded.datos_json,
            actualizado_en = excluded.actualizado_en",
    )
    .bind(t.id)
    .bind(&t.codigo)
    .bind(&t.app_clave_sync)
    .bind(&t.titulo)
    .bind(&t.descripcion)
    .bind(t.tipo.como_str())
    .bind(t.prioridad.como_str())
    .bind(t.estado.como_str())
    .bind(&t.reportado_por)
    .bind(&t.area_oficina)
    .bind(t.github_issue_numero)
    .bind(&t.github_issue_url)
    .bind(datos_json)
    .bind(&t.creado_en)
    .bind(&t.actualizado_en)
    .execute(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al actualizar caché de tickets: {e}")))?;

    Ok(())
}

/// Lista los tickets guardados en caché local (modo offline).
pub async fn listar_tickets_cache(
    bd: &SqlitePool,
    filtros: &FiltrosTickets,
) -> ResultadoDominio<Vec<Ticket>> {
    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new("SELECT * FROM cache_tickets WHERE 1 = 1");

    if let Some(app) = filtros
        .app_clave_sync
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        qb.push(" AND app_clave_sync = ").push_bind(app);
    }
    if let Some(estado) = filtros.estado {
        qb.push(" AND estado = ").push_bind(estado.como_str());
    }
    if let Some(tipo) = filtros.tipo {
        qb.push(" AND tipo = ").push_bind(tipo.como_str());
    }
    if let Some(prioridad) = filtros.prioridad {
        qb.push(" AND prioridad = ").push_bind(prioridad.como_str());
    }

    qb.push(" ORDER BY creado_en DESC, id DESC");

    let filas = qb
        .build_query_as::<FilaCacheTicket>()
        .fetch_all(bd)
        .await
        .map_err(|e| ErrorDominio::Interno(format!("Error al leer caché de tickets: {e}")))?;

    filas.into_iter().map(Ticket::try_from).collect()
}

/// Recupera el detalle de un ticket desde la caché local cuando no hay conexión VPS.
pub async fn obtener_detalle_cache(
    bd: &SqlitePool,
    id: i64,
) -> ResultadoDominio<Option<DetalleTicket>> {
    let fila = sqlx::query_as::<_, FilaCacheTicket>("SELECT * FROM cache_tickets WHERE id = ?")
        .bind(id)
        .fetch_optional(bd)
        .await
        .map_err(|e| ErrorDominio::Interno(format!("Error al consultar caché de ticket: {e}")))?;

    let Some(f) = fila else {
        return Ok(None);
    };

    let extra: DatosCacheExtra = serde_json::from_str(&f.datos_json).unwrap_or_default();
    let ticket = Ticket::try_from(f)?;
    Ok(Some(DetalleTicket {
        ticket,
        adjuntos: extra.adjuntos,
        comentarios: extra.comentarios,
    }))
}

#[derive(Debug, FromRow)]
struct FilaConteoTicket {
    estado: String,
    cantidad: i64,
}

/// Calcula los totales rápidos de tickets desde la caché local para el tablero Bento.
pub async fn obtener_resumen_tablero(bd: &SqlitePool) -> ResultadoDominio<ResumenTicketsTablero> {
    let filas = sqlx::query_as::<_, FilaConteoTicket>(
        "SELECT estado, COUNT(*) AS cantidad FROM cache_tickets GROUP BY estado",
    )
    .fetch_all(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al resumir tickets: {e}")))?;

    let mut resumen = ResumenTicketsTablero::default();
    for f in filas {
        match f.estado.as_str() {
            "nuevo" => {
                resumen.nuevos = f.cantidad;
                resumen.total_abiertos += f.cantidad;
            }
            "en_revision" => {
                resumen.en_revision = f.cantidad;
                resumen.total_abiertos += f.cantidad;
            }
            "en_progreso" => {
                resumen.en_progreso = f.cantidad;
                resumen.total_abiertos += f.cantidad;
            }
            _ => {}
        }
    }

    Ok(resumen)
}
