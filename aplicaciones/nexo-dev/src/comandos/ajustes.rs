//! Comandos Tauri para ajustes visuales, branding, IDE, GitHub token y URL pública VPS.

use crate::bd::ajustes::{self, ActualizarAjustesDto};
use crate::estado::EstadoLocal;
use crate::servicios::ventana::actualizar_icono_ventana;
use nexo_compartido::ajustes::EstadoAjustes;
use nexo_compartido::errores::ResultadoDominio;
use tauri::{AppHandle, Manager, State};

#[tauri::command]
pub async fn obtener_ajustes(estado: State<'_, EstadoLocal>) -> ResultadoDominio<EstadoAjustes> {
    ajustes::obtener_estado_ajustes(&estado.bd, &estado.ruta_datos).await
}

#[tauri::command]
pub async fn actualizar_ajustes(
    estado: State<'_, EstadoLocal>,
    dto: ActualizarAjustesDto,
) -> ResultadoDominio<EstadoAjustes> {
    ajustes::actualizar_ajustes(&estado.bd, &estado.ruta_datos, dto).await
}

#[tauri::command]
pub async fn guardar_icono_personalizado(
    app: AppHandle,
    estado: State<'_, EstadoLocal>,
    nombre_archivo: String,
    data_url: String,
) -> ResultadoDominio<EstadoAjustes> {
    let (siguiente, bytes) = ajustes::guardar_icono_personalizado(
        &estado.bd,
        &estado.ruta_datos,
        &nombre_archivo,
        &data_url,
    )
    .await?;

    if let Some(ventana) = app.get_webview_window("principal") {
        actualizar_icono_ventana(&ventana, &bytes);
    }

    Ok(siguiente)
}

#[tauri::command]
pub async fn obtener_icono_personalizado_data_url(
    estado: State<'_, EstadoLocal>,
) -> ResultadoDominio<Option<String>> {
    ajustes::leer_icono_personalizado_data_url(&estado.ruta_datos)
}

#[tauri::command]
pub async fn restablecer_ajustes(
    estado: State<'_, EstadoLocal>,
) -> ResultadoDominio<EstadoAjustes> {
    ajustes::restablecer_ajustes(&estado.bd, &estado.ruta_datos).await
}

#[tauri::command]
pub async fn guardar_token_github(
    estado: State<'_, EstadoLocal>,
    token: String,
) -> ResultadoDominio<bool> {
    ajustes::guardar_token_github(&estado.bd, &token).await
}

#[tauri::command]
pub async fn guardar_url_publica_vps(
    estado: State<'_, EstadoLocal>,
    url: String,
) -> ResultadoDominio<String> {
    ajustes::guardar_url_publica_vps(&estado.bd, &url).await
}
