//! Lanzador seguro de carpetas locales y editores de código (IDE) sin consola ni shell.

use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Valida que el comando del IDE no contenga metacaracteres ni saltos de línea de shell.
pub fn validar_comando_ide(comando_ide: &str) -> ResultadoDominio<String> {
    let limpio = comando_ide.trim().trim_matches('"').trim();
    if limpio.is_empty() {
        return Err(ErrorDominio::Validacion(
            "No hay un comando de IDE configurado.".into(),
        ));
    }
    if limpio.chars().count() > 260 {
        return Err(ErrorDominio::Validacion(
            "El comando del IDE excede la longitud permitida.".into(),
        ));
    }

    let contiene_caracter_peligroso = limpio.chars().any(|c| {
        c.is_control()
            || matches!(
                c,
                '&' | '|' | ';' | '<' | '>' | '^' | '%' | '!' | '`' | '$' | '"' | '\''
            )
    });

    if contiene_caracter_peligroso {
        return Err(ErrorDominio::Validacion(
            "El comando del IDE contiene caracteres no permitidos.".into(),
        ));
    }

    Ok(limpio.to_string())
}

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

/// Abre la carpeta del proyecto en el IDE configurado sin invocar `cmd /c start`.
pub fn abrir_en_ide(comando_ide: &str, ruta_local: &Path) -> ResultadoDominio<()> {
    validar_carpeta(ruta_local)?;
    let limpio = validar_comando_ide(comando_ide)?;
    let ejecutable = resolver_ejecutable_ide(&limpio);

    let mut cmd = Command::new(&ejecutable);
    cmd.arg(ruta_local)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    cmd.spawn()
        .map_err(|e| ErrorDominio::Interno(format!("No se pudo abrir el IDE '{limpio}': {e}")))?;

    Ok(())
}

fn resolver_ejecutable_ide(comando: &str) -> PathBuf {
    let directo = PathBuf::from(comando);
    if directo.is_file() {
        return directo;
    }

    #[cfg(target_os = "windows")]
    {
        let extensiones = ["exe", "cmd", "bat", "com"];
        if directo.extension().is_none() {
            for ext in extensiones {
                let candidato = PathBuf::from(format!("{comando}.{ext}"));
                if candidato.is_file() {
                    return candidato;
                }
            }
        }

        if let Some(path_var) = std::env::var_os("PATH") {
            for carpeta in std::env::split_paths(&path_var) {
                let exacto = carpeta.join(comando);
                if exacto.is_file() {
                    return exacto;
                }
                if directo.extension().is_none() {
                    for ext in extensiones {
                        let con_ext = carpeta.join(format!("{comando}.{ext}"));
                        if con_ext.is_file() {
                            return con_ext;
                        }
                    }
                }
            }
        }
    }

    directo
}

fn validar_carpeta(ruta: &Path) -> ResultadoDominio<()> {
    if ruta.as_os_str().is_empty() || !ruta.exists() || !ruta.is_dir() {
        return Err(ErrorDominio::NoEncontrado(
            "El proyecto no tiene una carpeta local válida.".into(),
        ));
    }

    if let Some(texto) = ruta.to_str() {
        if texto.chars().any(|c| c.is_control()) {
            return Err(ErrorDominio::Validacion(
                "La ruta de la carpeta contiene caracteres de control inválidos.".into(),
            ));
        }
    }

    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn acepta_comandos_ide_validos() {
        assert_eq!(validar_comando_ide("code").unwrap(), "code");
        assert_eq!(
            validar_comando_ide("  \"antigravity\" ").unwrap(),
            "antigravity"
        );
        assert_eq!(
            validar_comando_ide(r"C:\Program Files\Microsoft VS Code\Code.exe").unwrap(),
            r"C:\Program Files\Microsoft VS Code\Code.exe"
        );
    }

    #[test]
    fn rechaza_comandos_ide_con_metacaracteres_de_shell() {
        for malicioso in [
            "",
            "   ",
            "code & calc.exe",
            "code | whoami",
            "code;dir",
            "%COMSPEC%",
            "code\ncalc",
            "code > salida.txt",
        ] {
            assert!(
                validar_comando_ide(malicioso).is_err(),
                "Debió rechazar: {malicioso}"
            );
        }
    }
}
