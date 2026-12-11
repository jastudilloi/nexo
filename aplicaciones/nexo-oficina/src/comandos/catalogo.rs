//! Comandos Tauri para consultar el catálogo de aplicaciones en producción.

use crate::cliente_vps;
use crate::estado::EstadoOficina;
use nexo_compartido::errores::ResultadoDominio;
use nexo_compartido::proyecto::AppProduccion;
use tauri::State;

#[tauri::command]
pub async fn listar_apps_produccion(
    estado: State<'_, EstadoOficina>,
) -> ResultadoDominio<Vec<AppProduccion>> {
    cliente_vps::listar_apps_produccion(&estado).await
}
