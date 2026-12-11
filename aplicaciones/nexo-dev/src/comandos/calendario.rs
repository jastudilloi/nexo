//! Comandos Tauri para eventos personalizados del calendario.

use crate::bd::calendario;
use crate::estado::EstadoLocal;
use nexo_compartido::calendario::{
    ActualizarEventoCalendarioDto, CrearEventoCalendarioDto, EventoCalendario,
};
use nexo_compartido::errores::ResultadoDominio;
use tauri::State;

#[tauri::command]
pub async fn listar_eventos_calendario(
    estado: State<'_, EstadoLocal>,
) -> ResultadoDominio<Vec<EventoCalendario>> {
    calendario::listar_eventos(&estado.bd).await
}

#[tauri::command]
pub async fn crear_evento_calendario(
    estado: State<'_, EstadoLocal>,
    dto: CrearEventoCalendarioDto,
) -> ResultadoDominio<EventoCalendario> {
    calendario::crear_evento(&estado.bd, &dto).await
}

#[tauri::command]
pub async fn actualizar_evento_calendario(
    estado: State<'_, EstadoLocal>,
    id: i64,
    dto: ActualizarEventoCalendarioDto,
) -> ResultadoDominio<EventoCalendario> {
    calendario::actualizar_evento(&estado.bd, id, &dto).await
}

#[tauri::command]
pub async fn eliminar_evento_calendario(
    estado: State<'_, EstadoLocal>,
    id: i64,
) -> ResultadoDominio<()> {
    calendario::eliminar_evento(&estado.bd, id).await
}
