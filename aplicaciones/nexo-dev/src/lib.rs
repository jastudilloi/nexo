//! Librería principal de la aplicación de escritorio `Nexo.exe` (Tauri v2).

pub mod bd;
pub mod comandos;
pub mod estado;
pub mod servicios;

use crate::estado::{inicializar_estado_en_ruta, obtener_directorio_datos_usuario};
use crate::servicios::cliente_vps::iniciar_escucha_sse;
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
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let ruta_datos = obtener_directorio_datos_usuario();
            let estado = tauri::async_runtime::block_on(inicializar_estado_en_ruta(&ruta_datos))
                .map_err(|e| std::io::Error::other(e.to_string()))?;

            app.manage(estado.clone());
            iniciar_escucha_sse(app.handle().clone(), estado);

            if let Some(ventana) = app.get_webview_window("principal") {
                aplicar_efecto_acrylic(&ventana);
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            comandos::proyectos::listar_proyectos,
            comandos::proyectos::obtener_proyecto,
            comandos::proyectos::crear_proyecto,
            comandos::proyectos::actualizar_proyecto,
            comandos::proyectos::eliminar_proyecto,
            comandos::notas::crear_nota,
            comandos::notas::actualizar_nota,
            comandos::notas::eliminar_nota,
            comandos::archivos::obtener_arbol_archivos,
            comandos::archivos::leer_archivo_proyecto,
            comandos::archivos::listar_repos_github,
            comandos::archivos::abrir_proyecto_local,
            comandos::grafo::construir_grafo_dependencias,
            comandos::git_releases::obtener_commits_proyecto,
            comandos::git_releases::obtener_estado_git,
            comandos::git_releases::listar_releases,
            comandos::git_releases::crear_release,
            comandos::tablero::obtener_tablero,
            comandos::calendario::listar_eventos_calendario,
            comandos::calendario::crear_evento_calendario,
            comandos::calendario::actualizar_evento_calendario,
            comandos::calendario::eliminar_evento_calendario,
            comandos::ajustes::obtener_ajustes,
            comandos::ajustes::actualizar_ajustes,
            comandos::ajustes::guardar_icono_personalizado,
            comandos::ajustes::obtener_icono_personalizado_data_url,
            comandos::ajustes::restablecer_ajustes,
            comandos::ajustes::guardar_token_github,
            comandos::ajustes::guardar_url_publica_vps,
            comandos::vps_tickets::estado_conexion_vps,
            comandos::vps_tickets::probar_conexion_vps,
            comandos::vps_tickets::iniciar_sesion_vps,
            comandos::vps_tickets::cerrar_sesion_vps,
            comandos::vps_tickets::sincronizar_apps_vps,
            comandos::vps_tickets::listar_tickets_oficina,
            comandos::vps_tickets::obtener_detalle_ticket_oficina,
            comandos::vps_tickets::obtener_captura_ticket_data_url,
            comandos::vps_tickets::actualizar_ticket_oficina,
            comandos::vps_tickets::comentar_ticket_oficina,
            comandos::vps_tickets::convertir_ticket_a_nota,
            comandos::vps_tickets::publicar_ticket_github_issue,
            comandos::vps_tickets::listar_usuarios_oficina,
            comandos::vps_tickets::crear_usuario_oficina,
            comandos::vps_tickets::actualizar_usuario_oficina,
            comandos::actualizacion::obtener_version_app,
            comandos::actualizacion::buscar_actualizacion,
            comandos::actualizacion::instalar_actualizacion,
        ])
        .run(tauri::generate_context!())
        .expect("Error fatal al ejecutar Nexo");
}
