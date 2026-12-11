//! Comando Tauri del tablero principal Bento.

use crate::bd::tablero::{obtener_datos_tablero, DatosTablero};
use crate::estado::EstadoLocal;
use nexo_compartido::errores::ResultadoDominio;
use tauri::State;

#[tauri::command]
pub async fn obtener_tablero(estado: State<'_, EstadoLocal>) -> ResultadoDominio<DatosTablero> {
    obtener_datos_tablero(&estado.bd).await
}
