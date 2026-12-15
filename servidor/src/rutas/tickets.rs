//! Rutas HTTP para tickets, comentarios y descarga segura de capturas.

use crate::bd::tickets::{self, ArchivoCapturaEntrada};
use crate::errores::ErrorApi;
use crate::estado::EstadoServidor;
use crate::middleware::autenticacion::{SoloAdministrador, UsuarioAutenticado};
use crate::servicios::almacenamiento::leer_captura;
use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Multipart, Path, Query, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{HeaderValue, StatusCode};
use axum::response::Response;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use nexo_compartido::autenticacion::RolUsuario;
use nexo_compartido::errores::ErrorDominio;
use nexo_compartido::ticket::{
    ActualizarTicketAdminDto, ComentarioTicket, CrearComentarioTicketDto, CrearTicketDto,
    DetalleTicket, EstadoTicket, EventoTiempoReal, FiltrosTickets, PrioridadTicket, Ticket,
    TipoTicket, MAX_ADJUNTOS_POR_TICKET, MAX_BYTES_ADJUNTO,
};
use serde::Deserialize;
use std::str::FromStr;

const LIMITE_CUERPO_MULTIPART: usize = 45 * 1024 * 1024;

#[derive(Debug, Deserialize)]
struct ConsultaFiltrosTickets {
    app_clave_sync: Option<String>,
    estado: Option<String>,
    tipo: Option<String>,
    prioridad: Option<String>,
}

/// Registra todas las rutas de tickets, comentarios y adjuntos.
pub fn enrutador() -> Router<EstadoServidor> {
    let ruta_creacion = Router::new()
        .route("/api/tickets", get(listar_tickets).post(crear_ticket))
        .layer(DefaultBodyLimit::max(LIMITE_CUERPO_MULTIPART));

    Router::new()
        .merge(ruta_creacion)
        .route("/api/tickets/{id}", get(obtener_detalle_ticket))
        .route("/api/admin/tickets/{id}", patch(actualizar_ticket_admin))
        .route("/api/tickets/{id}/comentarios", post(comentar_ticket))
        .route("/api/adjuntos/{id}", get(descargar_adjunto))
        .route(
            "/api/publico/adjuntos/{token}",
            get(descargar_adjunto_publico),
        )
}

async fn listar_tickets(
    State(estado): State<EstadoServidor>,
    UsuarioAutenticado(_usuario): UsuarioAutenticado,
    Query(q): Query<ConsultaFiltrosTickets>,
) -> Result<Json<Vec<Ticket>>, ErrorApi> {
    let filtros = FiltrosTickets {
        app_clave_sync: q.app_clave_sync,
        estado: q
            .estado
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(EstadoTicket::from_str)
            .transpose()?,
        tipo: q
            .tipo
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(TipoTicket::from_str)
            .transpose()?,
        prioridad: q
            .prioridad
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(PrioridadTicket::from_str)
            .transpose()?,
    };

    let lista = tickets::listar_tickets(&estado.bd, &filtros).await?;
    Ok(Json(lista))
}

async fn crear_ticket(
    State(estado): State<EstadoServidor>,
    UsuarioAutenticado(claims): UsuarioAutenticado,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<DetalleTicket>), ErrorApi> {
    let mut app_clave_sync = String::new();
    let mut titulo = String::new();
    let mut descripcion = String::new();
    let mut tipo = TipoTicket::Error;
    let mut prioridad = PrioridadTicket::Media;
    let mut reportado_por = claims.nombre_mostrar.clone();
    let mut area_oficina = claims.area.clone();
    let mut datos_json: Option<CrearTicketDto> = None;
    let mut capturas: Vec<ArchivoCapturaEntrada> = Vec::new();

    while let Some(campo) = multipart.next_field().await.map_err(|e| {
        ErrorApi(ErrorDominio::Validacion(format!(
            "Error al procesar formulario multipart: {e}"
        )))
    })? {
        let nombre_campo = campo.name().unwrap_or("").to_string();
        match nombre_campo.as_str() {
            "datos" => {
                let texto = leer_texto_campo(campo).await?;
                let parsed: CrearTicketDto = serde_json::from_str(&texto).map_err(|e| {
                    ErrorApi(ErrorDominio::Validacion(format!(
                        "JSON de ticket inválido: {e}"
                    )))
                })?;
                datos_json = Some(parsed);
            }
            "app_clave_sync" => app_clave_sync = leer_texto_campo(campo).await?,
            "titulo" => titulo = leer_texto_campo(campo).await?,
            "descripcion" => descripcion = leer_texto_campo(campo).await?,
            "tipo" => {
                let raw = leer_texto_campo(campo).await?;
                if !raw.trim().is_empty() {
                    tipo = TipoTicket::from_str(&raw)?;
                }
            }
            "prioridad" => {
                let raw = leer_texto_campo(campo).await?;
                if !raw.trim().is_empty() {
                    prioridad = PrioridadTicket::from_str(&raw)?;
                }
            }
            "reportado_por" => {
                let raw = leer_texto_campo(campo).await?;
                if !raw.trim().is_empty() {
                    reportado_por = raw;
                }
            }
            "area_oficina" => area_oficina = leer_texto_campo(campo).await?,
            "captura" | "capturas" | "adjunto" | "adjuntos" => {
                if capturas.len() >= MAX_ADJUNTOS_POR_TICKET {
                    return Err(ErrorApi(ErrorDominio::Validacion(format!(
                        "Solo se permiten hasta {MAX_ADJUNTOS_POR_TICKET} capturas por ticket."
                    ))));
                }
                let nombre_archivo = campo.file_name().unwrap_or("captura.png").to_string();
                let bytes = campo.bytes().await.map_err(|e| {
                    ErrorApi(ErrorDominio::Validacion(format!(
                        "No se pudo leer la captura adjunta: {e}"
                    )))
                })?;
                if bytes.len() > MAX_BYTES_ADJUNTO {
                    return Err(ErrorApi(ErrorDominio::Validacion(format!(
                        "La captura '{nombre_archivo}' supera el límite de 8 MB."
                    ))));
                }
                if !bytes.is_empty() {
                    capturas.push(ArchivoCapturaEntrada {
                        nombre_original: nombre_archivo,
                        bytes: bytes.to_vec(),
                    });
                }
            }
            _ => {}
        }
    }

    let mut dto = datos_json.unwrap_or(CrearTicketDto {
        app_clave_sync,
        titulo,
        descripcion,
        tipo,
        prioridad,
        reportado_por,
        area_oficina,
    });

    if claims.rol == RolUsuario::Oficina {
        dto.reportado_por = claims.nombre_mostrar;
        if !claims.area.trim().is_empty() {
            dto.area_oficina = claims.area;
        }
    } else {
        if dto.reportado_por.trim().is_empty() {
            dto.reportado_por = claims.nombre_mostrar;
        }
        if dto.area_oficina.trim().is_empty() {
            dto.area_oficina = claims.area;
        }
    }

    let creado = tickets::crear_ticket_con_adjuntos(
        &estado.bd,
        &estado.config.ruta_adjuntos,
        &dto,
        claims.usuario_id,
        capturas,
    )
    .await?;

    estado.eventos.publicar(EventoTiempoReal::TicketCreado {
        ticket_id: creado.ticket.id,
        codigo: creado.ticket.codigo.clone(),
        app_clave_sync: creado.ticket.app_clave_sync.clone(),
        titulo: creado.ticket.titulo.clone(),
    });

    Ok((StatusCode::CREATED, Json(creado)))
}

async fn leer_texto_campo(campo: axum::extract::multipart::Field<'_>) -> Result<String, ErrorApi> {
    campo.text().await.map_err(|e| {
        ErrorApi(ErrorDominio::Validacion(format!(
            "No se pudo leer campo de texto del formulario: {e}"
        )))
    })
}

async fn obtener_detalle_ticket(
    State(estado): State<EstadoServidor>,
    UsuarioAutenticado(_usuario): UsuarioAutenticado,
    Path(id): Path<i64>,
) -> Result<Json<DetalleTicket>, ErrorApi> {
    let detalle = tickets::obtener_detalle_ticket(&estado.bd, id)
        .await?
        .ok_or_else(|| ErrorApi(ErrorDominio::NoEncontrado("Ticket no encontrado.".into())))?;
    Ok(Json(detalle))
}

async fn actualizar_ticket_admin(
    State(estado): State<EstadoServidor>,
    SoloAdministrador(_admin): SoloAdministrador,
    Path(id): Path<i64>,
    Json(dto): Json<ActualizarTicketAdminDto>,
) -> Result<Json<Ticket>, ErrorApi> {
    let actualizado = tickets::actualizar_ticket_admin(&estado.bd, id, &dto)
        .await?
        .ok_or_else(|| ErrorApi(ErrorDominio::NoEncontrado("Ticket no encontrado.".into())))?;

    estado
        .eventos
        .publicar(EventoTiempoReal::TicketActualizado {
            ticket_id: actualizado.id,
            codigo: actualizado.codigo.clone(),
            estado: actualizado.estado,
        });

    Ok(Json(actualizado))
}

async fn comentar_ticket(
    State(estado): State<EstadoServidor>,
    UsuarioAutenticado(claims): UsuarioAutenticado,
    Path(id): Path<i64>,
    Json(dto): Json<CrearComentarioTicketDto>,
) -> Result<(StatusCode, Json<ComentarioTicket>), ErrorApi> {
    let comentario = tickets::crear_comentario(
        &estado.bd,
        id,
        &claims.nombre_mostrar,
        claims.rol,
        &dto.mensaje,
    )
    .await?;

    estado.eventos.publicar(EventoTiempoReal::ComentarioCreado {
        ticket_id: id,
        comentario_id: comentario.id,
        autor_nombre: comentario.autor_nombre.clone(),
    });

    Ok((StatusCode::CREATED, Json(comentario)))
}

async fn descargar_adjunto(
    State(estado): State<EstadoServidor>,
    UsuarioAutenticado(_usuario): UsuarioAutenticado,
    Path(id): Path<i64>,
) -> Result<Response, ErrorApi> {
    let (meta, ruta_relativa) = tickets::obtener_adjunto_por_id(&estado.bd, id)
        .await?
        .ok_or_else(|| ErrorApi(ErrorDominio::NoEncontrado("Adjunto no encontrado.".into())))?;

    construir_respuesta_imagen(&estado, &meta.tipo_mime, &ruta_relativa, true).await
}

async fn descargar_adjunto_publico(
    State(estado): State<EstadoServidor>,
    Path(token): Path<String>,
) -> Result<Response, ErrorApi> {
    if !estado.config.adjuntos_publicos {
        return Err(ErrorApi(ErrorDominio::NoEncontrado(
            "Recurso no disponible.".into(),
        )));
    }

    let (meta, ruta_relativa) = tickets::obtener_adjunto_por_token(&estado.bd, &token)
        .await?
        .ok_or_else(|| ErrorApi(ErrorDominio::NoEncontrado("Adjunto no encontrado.".into())))?;

    construir_respuesta_imagen(&estado, &meta.tipo_mime, &ruta_relativa, false).await
}

async fn construir_respuesta_imagen(
    estado: &EstadoServidor,
    tipo_mime: &str,
    ruta_relativa: &str,
    privado: bool,
) -> Result<Response, ErrorApi> {
    let bytes = leer_captura(&estado.config.ruta_adjuntos, ruta_relativa).await?;
    let mut respuesta = Response::new(Body::from(bytes));
    *respuesta.status_mut() = StatusCode::OK;

    if let Ok(ct) = HeaderValue::from_str(tipo_mime) {
        respuesta.headers_mut().insert(CONTENT_TYPE, ct);
    }
    let cache = if privado {
        "private, max-age=3600"
    } else {
        "public, max-age=3600"
    };
    respuesta
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static(cache));

    Ok(respuesta)
}
