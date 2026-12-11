//! Comandos Tauri para consultar e instalar actualizaciones firmadas desde GitHub Releases.

use nexo_compartido::actualizacion::{
    calcular_porcentaje, InfoActualizacion, ProgresoActualizacion,
};
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use tauri_plugin_updater::UpdaterExt;

const EVENTO_PROGRESO: &str = "nexo:progreso-actualizacion";

/// Devuelve la versión semántica embebida del ejecutable actual.
#[tauri::command]
pub fn obtener_version_app(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

/// Consulta el manifiesto público de actualizaciones en GitHub Releases.
#[tauri::command]
pub async fn buscar_actualizacion(app: AppHandle) -> ResultadoDominio<InfoActualizacion> {
    let version_actual = app.package_info().version.to_string();
    let actualizador = app
        .updater()
        .map_err(|e| ErrorDominio::Externo(format!("No se pudo iniciar el actualizador: {e}")))?;

    let resultado = actualizador.check().await.map_err(|e| {
        ErrorDominio::Externo(format!(
            "No se pudo consultar actualizaciones en GitHub: {e}"
        ))
    })?;

    if let Some(act) = resultado {
        Ok(InfoActualizacion {
            disponible: true,
            version_actual: act.current_version.to_string(),
            version_nueva: Some(act.version.to_string()),
            notas: act.body.clone(),
            fecha_publicacion: act.date.map(|d| d.to_string()),
        })
    } else {
        Ok(InfoActualizacion {
            disponible: false,
            version_actual,
            version_nueva: None,
            notas: None,
            fecha_publicacion: None,
        })
    }
}

/// Descarga, verifica la firma criptográfica, instala la actualización y reinicia la aplicación.
#[tauri::command]
pub async fn instalar_actualizacion(app: AppHandle) -> ResultadoDominio<()> {
    let actualizador = app
        .updater()
        .map_err(|e| ErrorDominio::Externo(format!("No se pudo iniciar el actualizador: {e}")))?;

    let act = actualizador
        .check()
        .await
        .map_err(|e| {
            ErrorDominio::Externo(format!(
                "No se pudo consultar actualizaciones en GitHub: {e}"
            ))
        })?
        .ok_or_else(|| {
            ErrorDominio::NoEncontrado("Ya tienes instalada la última versión disponible.".into())
        })?;

    let app_progreso = app.clone();
    let app_instalar = app.clone();
    let mut descargados: u64 = 0;

    act.download_and_install(
        move |tamano_bloque, total| {
            descargados = descargados.saturating_add(tamano_bloque as u64);
            let carga = ProgresoActualizacion {
                fase: "descargando".into(),
                descargados,
                total,
                porcentaje: calcular_porcentaje(descargados, total),
            };
            let _ = app_progreso.emit(EVENTO_PROGRESO, carga);
        },
        move || {
            let _ = app_instalar.emit(
                EVENTO_PROGRESO,
                ProgresoActualizacion {
                    fase: "instalando".into(),
                    descargados: 0,
                    total: None,
                    porcentaje: Some(100),
                },
            );
        },
    )
    .await
    .map_err(|e| {
        ErrorDominio::Externo(format!("Error al descargar o instalar actualización: {e}"))
    })?;

    let app_reinicio = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(300)).await;
        app_reinicio.restart();
    });

    Ok(())
}
