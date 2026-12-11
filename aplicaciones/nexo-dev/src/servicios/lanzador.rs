//! Lanzador de carpetas locales y editores de código (IDE) sin consola emergente.

use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use std::path::Path;
use std::process::{Command, Stdio};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Abre la carpeta local del proyecto en el Explorador del sistema operativo.
pub fn abrir_carpeta_local(ruta_local: &Path) -> ResultadoDominio<()> {
    validar_carpeta(ruta_local)?;

    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = Command::new("explorer");
        c.arg(ruta_local);
        c
    };

    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = Command::new("open");
        c.arg(ruta_local);
        c
    };

    #[cfg(all(unix, not(target_os = "macos")))]
    let mut cmd = {
        let mut c = Command::new("xdg-open");
        c.arg(ruta_local);
        c
    };

    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| ErrorDominio::Interno(format!("No se pudo abrir la carpeta: {e}")))?;

    Ok(())
}

/// Abre la carpeta del proyecto en el IDE configurado por el usuario.
pub fn abrir_en_ide(comando_ide: &str, ruta_local: &Path) -> ResultadoDominio<()> {
    validar_carpeta(ruta_local)?;

    let limpio = comando_ide.trim().trim_matches('"');
    if limpio.is_empty() {
        return Err(ErrorDominio::Validacion(
            "No hay un comando de IDE configurado.".into(),
        ));
    }

    #[cfg(target_os = "windows")]
    {
        let mut cmd = Command::new("cmd");
        cmd.args(["/c", "start", "", limpio])
            .arg(ruta_local)
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        cmd.spawn().map_err(|e| {
            ErrorDominio::Interno(format!("No se pudo abrir el IDE '{limpio}': {e}"))
        })?;
    }

    #[cfg(not(target_os = "windows"))]
    {
        Command::new(limpio)
            .arg(ruta_local)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| {
                ErrorDominio::Interno(format!("No se pudo abrir el IDE '{limpio}': {e}"))
            })?;
    }

    Ok(())
}

fn validar_carpeta(ruta: &Path) -> ResultadoDominio<()> {
    if ruta.as_os_str().is_empty() || !ruta.exists() || !ruta.is_dir() {
        return Err(ErrorDominio::NoEncontrado(
            "El proyecto no tiene una carpeta local válida.".into(),
        ));
    }
    Ok(())
}
