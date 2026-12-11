//! Comandos Tauri para conexión VPS, bandeja de tickets, conversión a nota y GitHub Issues.

use crate::bd::{ajustes, cache_tickets, notas, proyectos};
use crate::estado::EstadoLocal;
use crate::servicios::cliente_vps::{
    self, EstadoConexionVps, RespuestaTicketsOficina, ResultadoSincronizacion,
};
use crate::servicios::github;
use nexo_compartido::autenticacion::{
    ActualizarUsuarioOficinaDto, CrearUsuarioOficinaDto, UsuarioPublico,
};
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use nexo_compartido::nota::{CrearNotaDto, Nota, TipoNota};
use nexo_compartido::ticket::{
    etiquetas_github_para_ticket, generar_cuerpo_github_issue, ActualizarTicketAdminDto,
    ComentarioTicket, DetalleTicket, FiltrosTickets, Ticket, TipoTicket,
};
use tauri::State;

#[tauri::command]
pub async fn estado_conexion_vps(
    estado: State<'_, EstadoLocal>,
) -> ResultadoDominio<EstadoConexionVps> {
    Ok(cliente_vps::obtener_estado_conexion(&estado).await)
}

#[tauri::command]
pub async fn probar_conexion_vps(
    estado: State<'_, EstadoLocal>,
    url_servidor: String,
) -> ResultadoDominio<()> {
    cliente_vps::probar_salud_vps(&estado.http, &url_servidor).await
}

#[tauri::command]
pub async fn iniciar_sesion_vps(
    estado: State<'_, EstadoLocal>,
    url_servidor: String,
    usuario: String,
    contrasena: String,
) -> ResultadoDominio<EstadoConexionVps> {
    cliente_vps::iniciar_sesion_vps(&estado, &url_servidor, &usuario, &contrasena).await
}

#[tauri::command]
pub async fn cerrar_sesion_vps(
    estado: State<'_, EstadoLocal>,
) -> ResultadoDominio<EstadoConexionVps> {
    Ok(cliente_vps::cerrar_sesion_vps(&estado).await)
}

#[tauri::command]
pub async fn sincronizar_apps_vps(
    estado: State<'_, EstadoLocal>,
) -> ResultadoDominio<ResultadoSincronizacion> {
    cliente_vps::sincronizar_todos_pendientes(&estado).await
}

#[tauri::command]
pub async fn listar_tickets_oficina(
    estado: State<'_, EstadoLocal>,
    filtros: Option<FiltrosTickets>,
) -> ResultadoDominio<RespuestaTicketsOficina> {
    cliente_vps::listar_tickets_oficina(&estado, &filtros.unwrap_or_default()).await
}

#[tauri::command]
pub async fn obtener_detalle_ticket_oficina(
    estado: State<'_, EstadoLocal>,
    ticket_id: i64,
) -> ResultadoDominio<DetalleTicket> {
    cliente_vps::obtener_detalle_ticket(&estado, ticket_id).await
}

#[tauri::command]
pub async fn obtener_captura_ticket_data_url(
    estado: State<'_, EstadoLocal>,
    adjunto_id: i64,
) -> ResultadoDominio<String> {
    cliente_vps::obtener_captura_data_url(&estado, adjunto_id).await
}

#[tauri::command]
pub async fn actualizar_ticket_oficina(
    estado: State<'_, EstadoLocal>,
    ticket_id: i64,
    dto: ActualizarTicketAdminDto,
) -> ResultadoDominio<Ticket> {
    cliente_vps::actualizar_ticket(&estado, ticket_id, &dto).await
}

#[tauri::command]
pub async fn comentar_ticket_oficina(
    estado: State<'_, EstadoLocal>,
    ticket_id: i64,
    mensaje: String,
) -> ResultadoDominio<ComentarioTicket> {
    cliente_vps::comentar_ticket(&estado, ticket_id, &mensaje).await
}

#[tauri::command]
pub async fn convertir_ticket_a_nota(
    estado: State<'_, EstadoLocal>,
    ticket_id: i64,
    proyecto_id: Option<i64>,
) -> ResultadoDominio<Nota> {
    let detalle = cliente_vps::obtener_detalle_ticket(&estado, ticket_id).await?;
    let t = &detalle.ticket;

    let id_proyecto_destino = match proyecto_id {
        Some(id) => id,
        None => proyectos::obtener_por_clave_sync(&estado.bd, &t.app_clave_sync)
            .await?
            .map(|p| p.id)
            .ok_or_else(|| {
                ErrorDominio::NoEncontrado(
                    "No se encontró un proyecto local asociado a la aplicación del ticket.".into(),
                )
            })?,
    };

    let tipo_nota = match t.tipo {
        TipoTicket::Error => TipoNota::Error,
        TipoTicket::Mejora | TipoTicket::Peticion => TipoNota::Mejora,
        TipoTicket::Consulta => TipoNota::General,
    };

    let contenido = format!(
        "[{}] {} — Reportado por {} ({})",
        t.codigo, t.titulo, t.reportado_por, t.area_oficina
    );

    notas::crear_nota(
        &estado.bd,
        id_proyecto_destino,
        &CrearNotaDto {
            contenido,
            tipo: tipo_nota,
            fecha_limite: None,
            ticket_remoto_id: Some(t.id),
        },
    )
    .await
}

#[tauri::command]
pub async fn publicar_ticket_github_issue(
    estado: State<'_, EstadoLocal>,
    ticket_id: i64,
    proyecto_id: Option<i64>,
    titulo_personalizado: Option<String>,
) -> ResultadoDominio<Ticket> {
    let detalle = cliente_vps::obtener_detalle_ticket(&estado, ticket_id).await?;
    let mut repo_github = String::new();

    if let Some(pid) = proyecto_id {
        if let Some(proy) = proyectos::obtener_proyecto(&estado.bd, pid).await? {
            repo_github = proy.repositorio_github;
        }
    }
    if repo_github.trim().is_empty() {
        if let Some(proy) =
            proyectos::obtener_por_clave_sync(&estado.bd, &detalle.ticket.app_clave_sync).await?
        {
            repo_github = proy.repositorio_github;
        }
    }
    if repo_github.trim().is_empty() {
        repo_github = detalle.ticket.repositorio_github.clone();
    }

    if repo_github.trim().is_empty() {
        return Err(ErrorDominio::Validacion(
            "Asocia un repositorio de GitHub al proyecto antes de publicar el Issue.".into(),
        ));
    }

    let token = ajustes::obtener_token_github(&estado.bd)
        .await?
        .ok_or_else(|| {
            ErrorDominio::Validacion(
                "Configura tu GITHUB_TOKEN en Ajustes para crear Issues en GitHub.".into(),
            )
        })?;

    let url_publica = ajustes::obtener_url_publica_vps(&estado.bd).await?;
    let titulo = titulo_personalizado
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("[{}] {}", detalle.ticket.codigo, detalle.ticket.titulo));
    let cuerpo = generar_cuerpo_github_issue(&detalle, url_publica.as_deref());
    let etiquetas = etiquetas_github_para_ticket(&detalle.ticket.tipo, &detalle.ticket.prioridad);

    let issue = github::crear_issue_github(
        &estado.http,
        &token,
        &repo_github,
        &titulo,
        &cuerpo,
        etiquetas,
    )
    .await?;

    let actualizado = cliente_vps::actualizar_ticket(
        &estado,
        ticket_id,
        &ActualizarTicketAdminDto {
            estado: None,
            prioridad: None,
            github_issue_numero: Some(issue.numero),
            github_issue_url: Some(issue.url),
        },
    )
    .await?;

    let mut detalle_actualizado = detalle;
    detalle_actualizado.ticket = actualizado.clone();
    let _ = cache_tickets::guardar_detalle_ticket(&estado.bd, &detalle_actualizado).await;

    Ok(actualizado)
}

#[tauri::command]
pub async fn listar_usuarios_oficina(
    estado: State<'_, EstadoLocal>,
) -> ResultadoDominio<Vec<UsuarioPublico>> {
    cliente_vps::listar_usuarios_oficina(&estado).await
}

#[tauri::command]
pub async fn crear_usuario_oficina(
    estado: State<'_, EstadoLocal>,
    dto: CrearUsuarioOficinaDto,
) -> ResultadoDominio<UsuarioPublico> {
    cliente_vps::crear_usuario_oficina(&estado, &dto).await
}

#[tauri::command]
pub async fn actualizar_usuario_oficina(
    estado: State<'_, EstadoLocal>,
    usuario_id: i64,
    dto: ActualizarUsuarioOficinaDto,
) -> ResultadoDominio<UsuarioPublico> {
    cliente_vps::actualizar_usuario_oficina(&estado, usuario_id, &dto).await
}
