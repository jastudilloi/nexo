//! Persistencia de tickets, capturas adjuntas y comentarios en SQLite.

use crate::servicios::almacenamiento::{
    eliminar_capturas_silencioso, guardar_captura, CapturaGuardada,
};
use chrono::Utc;
use nexo_compartido::autenticacion::RolUsuario;
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use nexo_compartido::ticket::{
    formatear_codigo_ticket, validar_crear_ticket, ActualizarTicketAdminDto, AdjuntoTicket,
    ComentarioTicket, CrearTicketDto, DetalleTicket, EstadoTicket, FiltrosTickets, PrioridadTicket,
    Ticket, TipoTicket, MAX_ADJUNTOS_POR_TICKET,
};
use sqlx::{FromRow, QueryBuilder, Sqlite, SqlitePool};
use std::path::Path;
use std::str::FromStr;
use uuid::Uuid;

/// Archivo recibido en memoria desde multipart antes de persistirlo en disco.
#[derive(Debug)]
pub struct ArchivoCapturaEntrada {
    pub nombre_original: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, FromRow)]
struct FilaTicket {
    id: i64,
    codigo: String,
    app_clave_sync: String,
    app_nombre: String,
    app_version: String,
    repositorio_github: String,
    titulo: String,
    descripcion: String,
    tipo: String,
    prioridad: String,
    estado: String,
    reportado_por: String,
    area_oficina: String,
    github_issue_numero: Option<i64>,
    github_issue_url: Option<String>,
    cantidad_adjuntos: i64,
    creado_en: String,
    actualizado_en: String,
}

impl TryFrom<FilaTicket> for Ticket {
    type Error = ErrorDominio;

    fn try_from(f: FilaTicket) -> Result<Self, Self::Error> {
        Ok(Self {
            id: f.id,
            codigo: f.codigo,
            app_clave_sync: f.app_clave_sync,
            app_nombre: f.app_nombre,
            app_version: f.app_version,
            repositorio_github: f.repositorio_github,
            titulo: f.titulo,
            descripcion: f.descripcion,
            tipo: TipoTicket::from_str(&f.tipo)?,
            prioridad: PrioridadTicket::from_str(&f.prioridad)?,
            estado: EstadoTicket::from_str(&f.estado)?,
            reportado_por: f.reportado_por,
            area_oficina: f.area_oficina,
            github_issue_numero: f.github_issue_numero,
            github_issue_url: f.github_issue_url,
            cantidad_adjuntos: f.cantidad_adjuntos,
            creado_en: f.creado_en,
            actualizado_en: f.actualizado_en,
        })
    }
}

#[derive(Debug, FromRow)]
struct FilaAdjunto {
    id: i64,
    ticket_id: i64,
    token_acceso: String,
    nombre_original: String,
    ruta_relativa: String,
    tipo_mime: String,
    tamano_bytes: i64,
    creado_en: String,
}

impl From<FilaAdjunto> for AdjuntoTicket {
    fn from(f: FilaAdjunto) -> Self {
        Self {
            id: f.id,
            ticket_id: f.ticket_id,
            token_acceso: f.token_acceso,
            nombre_original: f.nombre_original,
            tipo_mime: f.tipo_mime,
            tamano_bytes: f.tamano_bytes,
            creado_en: f.creado_en,
        }
    }
}

#[derive(Debug, FromRow)]
struct FilaComentario {
    id: i64,
    ticket_id: i64,
    autor_nombre: String,
    autor_rol: String,
    mensaje: String,
    creado_en: String,
}

impl From<FilaComentario> for ComentarioTicket {
    fn from(f: FilaComentario) -> Self {
        Self {
            id: f.id,
            ticket_id: f.ticket_id,
            autor_nombre: f.autor_nombre,
            autor_rol: f.autor_rol,
            mensaje: f.mensaje,
            creado_en: f.creado_en,
        }
    }
}

/// Crea un ticket y guarda sus capturas de pantalla de forma atómica con rollback en disco si falla.
pub async fn crear_ticket_con_adjuntos(
    bd: &SqlitePool,
    ruta_adjuntos: &Path,
    dto: &CrearTicketDto,
    usuario_id: Option<i64>,
    capturas: Vec<ArchivoCapturaEntrada>,
) -> ResultadoDominio<DetalleTicket> {
    validar_crear_ticket(dto)?;

    if capturas.len() > MAX_ADJUNTOS_POR_TICKET {
        return Err(ErrorDominio::Validacion(format!(
            "Se permiten como máximo {MAX_ADJUNTOS_POR_TICKET} capturas por ticket."
        )));
    }

    let app_activa: Option<i64> =
        sqlx::query_scalar("SELECT activa FROM apps_produccion WHERE clave_sync = ?")
            .bind(dto.app_clave_sync.trim())
            .fetch_optional(bd)
            .await
            .map_err(|e| ErrorDominio::Interno(format!("Error al verificar aplicación: {e}")))?;

    match app_activa {
        None => {
            return Err(ErrorDominio::NoEncontrado(
                "La aplicación seleccionada no existe en producción.".into(),
            ))
        }
        Some(0) => {
            return Err(ErrorDominio::Validacion(
                "La aplicación seleccionada no está activa en producción.".into(),
            ))
        }
        Some(_) => {}
    }

    let mut tx = bd
        .begin()
        .await
        .map_err(|e| ErrorDominio::Interno(format!("Error al iniciar transacción: {e}")))?;

    let ahora = Utc::now().to_rfc3339();
    let codigo_temporal = format!("TMP-{}", Uuid::new_v4());

    let res = sqlx::query(
        "INSERT INTO tickets (
            codigo, app_clave_sync, titulo, descripcion, tipo, prioridad, estado,
            reportado_por, area_oficina, usuario_id, creado_en, actualizado_en
         ) VALUES (?, ?, ?, ?, ?, ?, 'nuevo', ?, ?, ?, ?, ?)",
    )
    .bind(&codigo_temporal)
    .bind(dto.app_clave_sync.trim())
    .bind(dto.titulo.trim())
    .bind(dto.descripcion.trim())
    .bind(dto.tipo.como_str())
    .bind(dto.prioridad.como_str())
    .bind(dto.reportado_por.trim())
    .bind(dto.area_oficina.trim())
    .bind(usuario_id)
    .bind(&ahora)
    .bind(&ahora)
    .execute(&mut *tx)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("No se pudo insertar el ticket: {e}")))?;

    let ticket_id = res.last_insert_rowid();
    let codigo_definitivo = formatear_codigo_ticket(ticket_id);

    sqlx::query("UPDATE tickets SET codigo = ? WHERE id = ?")
        .bind(&codigo_definitivo)
        .bind(ticket_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| ErrorDominio::Interno(format!("Error al asignar código de ticket: {e}")))?;

    let mut rutas_guardadas: Vec<String> = Vec::with_capacity(capturas.len());
    let mut metadatos_guardados: Vec<CapturaGuardada> = Vec::with_capacity(capturas.len());

    for captura in capturas {
        match guardar_captura(
            ruta_adjuntos,
            ticket_id,
            &captura.nombre_original,
            &captura.bytes,
        )
        .await
        {
            Ok(guardada) => {
                rutas_guardadas.push(guardada.ruta_relativa.clone());
                metadatos_guardados.push(guardada);
            }
            Err(err) => {
                eliminar_capturas_silencioso(ruta_adjuntos, &rutas_guardadas).await;
                return Err(err);
            }
        }
    }

    for meta in metadatos_guardados {
        if let Err(err) = sqlx::query(
            "INSERT INTO ticket_adjuntos (
                ticket_id, token_acceso, nombre_original, ruta_relativa, tipo_mime, tamano_bytes, creado_en
             ) VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(ticket_id)
        .bind(&meta.token_acceso)
        .bind(&meta.nombre_original)
        .bind(&meta.ruta_relativa)
        .bind(&meta.tipo_mime)
        .bind(meta.tamano_bytes)
        .bind(&ahora)
        .execute(&mut *tx)
        .await
        {
            eliminar_capturas_silencioso(ruta_adjuntos, &rutas_guardadas).await;
            return Err(ErrorDominio::Interno(format!(
                "No se pudo registrar adjunto en SQLite: {err}"
            )));
        }
    }

    if let Err(err) = tx.commit().await {
        eliminar_capturas_silencioso(ruta_adjuntos, &rutas_guardadas).await;
        return Err(ErrorDominio::Interno(format!(
            "No se pudo confirmar la creación del ticket: {err}"
        )));
    }

    obtener_detalle_ticket(bd, ticket_id)
        .await?
        .ok_or_else(|| ErrorDominio::Interno("No se pudo recuperar el ticket creado.".into()))
}

/// Lista tickets aplicando filtros opcionales por app, estado, tipo o prioridad.
pub async fn listar_tickets(
    bd: &SqlitePool,
    filtros: &FiltrosTickets,
) -> ResultadoDominio<Vec<Ticket>> {
    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT
            t.id,
            t.codigo,
            t.app_clave_sync,
            a.nombre AS app_nombre,
            a.version AS app_version,
            a.repositorio_github,
            t.titulo,
            t.descripcion,
            t.tipo,
            t.prioridad,
            t.estado,
            t.reportado_por,
            t.area_oficina,
            t.github_issue_numero,
            t.github_issue_url,
            (SELECT COUNT(*) FROM ticket_adjuntos ta WHERE ta.ticket_id = t.id) AS cantidad_adjuntos,
            t.creado_en,
            t.actualizado_en
         FROM tickets t
         JOIN apps_produccion a ON a.clave_sync = t.app_clave_sync
         WHERE 1 = 1",
    );

    if let Some(app) = filtros
        .app_clave_sync
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        qb.push(" AND t.app_clave_sync = ").push_bind(app);
    }
    if let Some(estado) = filtros.estado {
        qb.push(" AND t.estado = ").push_bind(estado.como_str());
    }
    if let Some(tipo) = filtros.tipo {
        qb.push(" AND t.tipo = ").push_bind(tipo.como_str());
    }
    if let Some(prioridad) = filtros.prioridad {
        qb.push(" AND t.prioridad = ")
            .push_bind(prioridad.como_str());
    }

    qb.push(" ORDER BY t.creado_en DESC, t.id DESC");

    let filas = qb
        .build_query_as::<FilaTicket>()
        .fetch_all(bd)
        .await
        .map_err(|e| ErrorDominio::Interno(format!("Error al listar tickets: {e}")))?;

    filas.into_iter().map(Ticket::try_from).collect()
}

/// Obtiene un ticket específico por ID sin adjuntos ni comentarios.
pub async fn obtener_ticket(bd: &SqlitePool, id: i64) -> ResultadoDominio<Option<Ticket>> {
    let fila = sqlx::query_as::<_, FilaTicket>(
        "SELECT
            t.id,
            t.codigo,
            t.app_clave_sync,
            a.nombre AS app_nombre,
            a.version AS app_version,
            a.repositorio_github,
            t.titulo,
            t.descripcion,
            t.tipo,
            t.prioridad,
            t.estado,
            t.reportado_por,
            t.area_oficina,
            t.github_issue_numero,
            t.github_issue_url,
            (SELECT COUNT(*) FROM ticket_adjuntos ta WHERE ta.ticket_id = t.id) AS cantidad_adjuntos,
            t.creado_en,
            t.actualizado_en
         FROM tickets t
         JOIN apps_produccion a ON a.clave_sync = t.app_clave_sync
         WHERE t.id = ?",
    )
    .bind(id)
    .fetch_optional(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al consultar ticket: {e}")))?;

    fila.map(Ticket::try_from).transpose()
}

/// Obtiene el detalle completo de un ticket incluyendo sus adjuntos y comentarios.
pub async fn obtener_detalle_ticket(
    bd: &SqlitePool,
    id: i64,
) -> ResultadoDominio<Option<DetalleTicket>> {
    let Some(ticket) = obtener_ticket(bd, id).await? else {
        return Ok(None);
    };

    let filas_adjuntos = sqlx::query_as::<_, FilaAdjunto>(
        "SELECT id, ticket_id, token_acceso, nombre_original, ruta_relativa, tipo_mime, tamano_bytes, creado_en
         FROM ticket_adjuntos
         WHERE ticket_id = ?
         ORDER BY id ASC",
    )
    .bind(id)
    .fetch_all(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al cargar adjuntos del ticket: {e}")))?;

    let filas_comentarios = sqlx::query_as::<_, FilaComentario>(
        "SELECT id, ticket_id, autor_nombre, autor_rol, mensaje, creado_en
         FROM ticket_comentarios
         WHERE ticket_id = ?
         ORDER BY creado_en ASC, id ASC",
    )
    .bind(id)
    .fetch_all(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al cargar comentarios del ticket: {e}")))?;

    Ok(Some(DetalleTicket {
        ticket,
        adjuntos: filas_adjuntos
            .into_iter()
            .map(AdjuntoTicket::from)
            .collect(),
        comentarios: filas_comentarios
            .into_iter()
            .map(ComentarioTicket::from)
            .collect(),
    }))
}

/// Actualiza estado, prioridad o referencia de GitHub Issue desde `Nexo.exe`.
pub async fn actualizar_ticket_admin(
    bd: &SqlitePool,
    id: i64,
    dto: &ActualizarTicketAdminDto,
) -> ResultadoDominio<Option<Ticket>> {
    let Some(actual) = obtener_ticket(bd, id).await? else {
        return Ok(None);
    };

    let estado = dto.estado.unwrap_or(actual.estado);
    let prioridad = dto.prioridad.unwrap_or(actual.prioridad);
    let github_issue_numero = dto.github_issue_numero.or(actual.github_issue_numero);
    let github_issue_url = dto
        .github_issue_url
        .as_deref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or(actual.github_issue_url);
    let ahora = Utc::now().to_rfc3339();

    sqlx::query(
        "UPDATE tickets
         SET estado = ?, prioridad = ?, github_issue_numero = ?, github_issue_url = ?, actualizado_en = ?
         WHERE id = ?",
    )
    .bind(estado.como_str())
    .bind(prioridad.como_str())
    .bind(github_issue_numero)
    .bind(github_issue_url)
    .bind(ahora)
    .bind(id)
    .execute(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al actualizar ticket: {e}")))?;

    obtener_ticket(bd, id).await
}

/// Agrega un comentario al hilo de conversación de un ticket.
pub async fn crear_comentario(
    bd: &SqlitePool,
    ticket_id: i64,
    autor_nombre: &str,
    autor_rol: RolUsuario,
    mensaje: &str,
) -> ResultadoDominio<ComentarioTicket> {
    let limpio = mensaje.trim();
    if limpio.is_empty() || limpio.chars().count() > 4000 {
        return Err(ErrorDominio::Validacion(
            "El mensaje del comentario debe tener entre 1 y 4000 caracteres.".into(),
        ));
    }

    if obtener_ticket(bd, ticket_id).await?.is_none() {
        return Err(ErrorDominio::NoEncontrado("Ticket no encontrado.".into()));
    }

    let ahora = Utc::now().to_rfc3339();
    let res = sqlx::query(
        "INSERT INTO ticket_comentarios (ticket_id, autor_nombre, autor_rol, mensaje, creado_en)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(ticket_id)
    .bind(autor_nombre.trim())
    .bind(autor_rol.como_str())
    .bind(limpio)
    .bind(&ahora)
    .execute(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al guardar comentario: {e}")))?;

    let _ = sqlx::query("UPDATE tickets SET actualizado_en = ? WHERE id = ?")
        .bind(&ahora)
        .bind(ticket_id)
        .execute(bd)
        .await;

    let id = res.last_insert_rowid();
    Ok(ComentarioTicket {
        id,
        ticket_id,
        autor_nombre: autor_nombre.trim().to_string(),
        autor_rol: autor_rol.como_str().to_string(),
        mensaje: limpio.to_string(),
        creado_en: ahora,
    })
}

/// Busca metadatos y ruta relativa de un adjunto por ID numérico.
pub async fn obtener_adjunto_por_id(
    bd: &SqlitePool,
    id: i64,
) -> ResultadoDominio<Option<(AdjuntoTicket, String)>> {
    let fila = sqlx::query_as::<_, FilaAdjunto>(
        "SELECT id, ticket_id, token_acceso, nombre_original, ruta_relativa, tipo_mime, tamano_bytes, creado_en
         FROM ticket_adjuntos WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al buscar adjunto: {e}")))?;

    Ok(fila.map(|f| {
        let ruta = f.ruta_relativa.clone();
        (AdjuntoTicket::from(f), ruta)
    }))
}

/// Busca metadatos y ruta relativa de un adjunto por su token UUID.
pub async fn obtener_adjunto_por_token(
    bd: &SqlitePool,
    token: &str,
) -> ResultadoDominio<Option<(AdjuntoTicket, String)>> {
    let fila = sqlx::query_as::<_, FilaAdjunto>(
        "SELECT id, ticket_id, token_acceso, nombre_original, ruta_relativa, tipo_mime, tamano_bytes, creado_en
         FROM ticket_adjuntos WHERE token_acceso = ?",
    )
    .bind(token.trim())
    .fetch_optional(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al buscar adjunto por token: {e}")))?;

    Ok(fila.map(|f| {
        let ruta = f.ruta_relativa.clone();
        (AdjuntoTicket::from(f), ruta)
    }))
}
