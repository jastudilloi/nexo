//! Comandos Tauri para crear, editar y eliminar notas técnicas.

use crate::bd::notas;
use crate::estado::EstadoLocal;
use nexo_compartido::errores::ResultadoDominio;
use nexo_compartido::nota::{ActualizarNotaDto, CrearNotaDto, Nota};
use tauri::State;

#[tauri::command]
pub async fn crear_nota(
    estado: State<'_, EstadoLocal>,
    proyecto_id: i64,
    dto: CrearNotaDto,
) -> ResultadoDominio<Nota> {
    notas::crear_nota(&estado.bd, proyecto_id, &dto).await
}

#[tauri::command]
pub async fn actualizar_nota(
    estado: State<'_, EstadoLocal>,
    id: i64,
    dto: ActualizarNotaDto,
) -> ResultadoDominio<Nota> {
    notas::actualizar_nota(&estado.bd, id, &dto).await
}

#[tauri::command]
pub async fn eliminar_nota(estado: State<'_, EstadoLocal>, id: i64) -> ResultadoDominio<()> {
    notas::eliminar_nota(&estado.bd, id).await
}
