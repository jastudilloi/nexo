//! Librería principal de la aplicación de escritorio `Nexo.exe` (Tauri v2).

pub mod bd;
pub mod estado;
pub mod servicios;

use crate::estado::{inicializar_estado_en_ruta, obtener_directorio_datos_usuario};
use crate::servicios::ventana::aplicar_efecto_acrylic;
use tauri::Manager;
use tracing_subscriber::EnvFilter;

/// Configura e inicia la ventana principal de Tauri v2 con SQLite offline-first y Acrylic.
pub fn ejecutar() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("nexo_dev=info")),
        )
        .try_init();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Some(ventana) = app.get_webview_window("principal") {
                let _ = ventana.unminimize();
                let _ = ventana.show();
                let _ = ventana.set_focus();
            }
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let ruta_datos = obtener_directorio_datos_usuario();
            let estado = tauri::async_runtime::block_on(inicializar_estado_en_ruta(&ruta_datos))
                .map_err(|e| std::io::Error::other(e.to_string()))?;

            app.manage(estado);

            if let Some(ventana) = app.get_webview_window("principal") {
                aplicar_efecto_acrylic(&ventana);
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Error fatal al ejecutar Nexo");
}
