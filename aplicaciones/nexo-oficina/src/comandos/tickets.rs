//! Comandos Tauri para crear, listar y comentar tickets con capturas desde oficina.

use crate::cliente_vps::{self, CapturaSubidaDto};
use crate::estado::EstadoOficina;
use nexo_compartido::errores::ResultadoDominio;
use nexo_compartido::ticket::{
    ComentarioTicket, CrearTicketDto, DetalleTicket, FiltrosTickets, Ticket,
};
use tauri::State;

#[tauri::command]
pub async fn listar_tickets_oficina(
    estado: State<'_, EstadoOficina>,
    filtros: Option<FiltrosTickets>,
) -> ResultadoDominio<Vec<Ticket>> {
    cliente_vps::listar_tickets(&estado, &filtros.unwrap_or_default()).await
}

#[tauri::command]
pub async fn obtener_detalle_ticket_oficina(
    estado: State<'_, EstadoOficina>,
    ticket_id: i64,
) -> ResultadoDominio<DetalleTicket> {
    cliente_vps::obtener_detalle_ticket(&estado, ticket_id).await
}

#[tauri::command]
pub async fn crear_ticket_oficina(
    estado: State<'_, EstadoOficina>,
    dto: CrearTicketDto,
    capturas: Vec<CapturaSubidaDto>,
) -> ResultadoDominio<DetalleTicket> {
    cliente_vps::crear_ticket_con_capturas(&estado, &dto, capturas).await
}

#[tauri::command]
pub async fn comentar_ticket_oficina(
    estado: State<'_, EstadoOficina>,
    ticket_id: i64,
    mensaje: String,
) -> ResultadoDominio<ComentarioTicket> {
    cliente_vps::comentar_ticket(&estado, ticket_id, &mensaje).await
}

#[tauri::command]
pub async fn obtener_captura_oficina_data_url(
    estado: State<'_, EstadoOficina>,
    adjunto_id: i64,
) -> ResultadoDominio<String> {
    cliente_vps::obtener_captura_data_url(&estado, adjunto_id).await
}
