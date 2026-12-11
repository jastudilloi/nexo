//! Librería principal de `Nexo Oficina.exe` (Tauri v2 ligero, solo oficina).

pub mod cliente_vps;
pub mod comandos;
pub mod configuracion;
pub mod estado;

use crate::cliente_vps::iniciar_escucha_sse;
use crate::configuracion::obtener_directorio_datos_oficina;
use crate::estado::inicializar_estado_oficina;
use tauri::{Manager, WebviewWindow};
use tracing_subscriber::EnvFilter;

/// Configura e inicia la ventana principal de `Nexo Oficina`.
pub fn ejecutar() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("nexo_oficina=info")),
        )
        .try_init();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Some(ventana) = app.get_webview_window("oficina") {
                let _ = ventana.unminimize();
                let _ = ventana.show();
                let _ = ventana.set_focus();
            }
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let ruta_datos = obtener_directorio_datos_oficina();
            let estado = inicializar_estado_oficina(&ruta_datos)
                .map_err(|e| std::io::Error::other(e.to_string()))?;

            app.manage(estado.clone());
            iniciar_escucha_sse(app.handle().clone(), estado);

            if let Some(ventana) = app.get_webview_window("oficina") {
                aplicar_acrylic_oficina(&ventana);
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            comandos::conexion::obtener_config_oficina,
            comandos::conexion::guardar_url_vps_oficina,
            comandos::conexion::probar_servidor_oficina,
            comandos::conexion::estado_sesion_oficina,
            comandos::conexion::iniciar_sesion_cuenta_oficina,
            comandos::conexion::iniciar_acceso_rapido_oficina,
            comandos::conexion::cerrar_sesion_oficina,
            comandos::catalogo::listar_apps_produccion,
            comandos::tickets::listar_tickets_oficina,
            comandos::tickets::obtener_detalle_ticket_oficina,
            comandos::tickets::crear_ticket_oficina,
            comandos::tickets::comentar_ticket_oficina,
            comandos::tickets::obtener_captura_oficina_data_url,
            comandos::actualizacion::obtener_version_app,
            comandos::actualizacion::buscar_actualizacion,
            comandos::actualizacion::instalar_actualizacion,
        ])
        .run(tauri::generate_context!())
        .expect("Error fatal al ejecutar Nexo Oficina");
}

fn aplicar_acrylic_oficina(ventana: &WebviewWindow) {
    #[cfg(target_os = "windows")]
    {
        if let Err(err) = window_vibrancy::apply_acrylic(ventana, Some((5, 11, 16, 125))) {
            tracing::warn!("No se pudo aplicar efecto Acrylic en Nexo Oficina: {err}");
        }
    }

    #[cfg(target_os = "macos")]
    {
        use window_vibrancy::{apply_vibrancy, NSVisualEffectMaterial};
        let _ = apply_vibrancy(ventana, NSVisualEffectMaterial::HudWindow, None, None);
    }
}
