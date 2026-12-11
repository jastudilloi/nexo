//! Operaciones Git locales sin ventanas emergentes negras en Windows.

use nexo_compartido::release::{EstadoGit, InfoCommit, ResultadoCommitGit};
use std::path::Path;
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn comando_git(ruta_raiz: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.current_dir(ruta_raiz).env("GIT_TERMINAL_PROMPT", "0");

    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    cmd
}

/// Obtiene los últimos commits del repositorio Git local.
pub fn obtener_commits_locales(ruta_raiz: &Path, limite: usize) -> Vec<InfoCommit> {
    if !ruta_raiz.exists() || !ruta_raiz.is_dir() {
        return Vec::new();
    }

    let salida = comando_git(ruta_raiz)
        .args([
            "log",
            "-n",
            &limite.to_string(),
            "--pretty=format:%h|%s|%an|%ad",
            "--date=short",
        ])
        .output();

    let Ok(out) = salida else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }

    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|linea| {
            let mut partes = linea.splitn(4, '|');
            InfoCommit {
                hash: partes.next().unwrap_or("").to_string(),
                mensaje: partes.next().unwrap_or("").to_string(),
                autor: partes.next().unwrap_or("").to_string(),
                fecha: partes.next().unwrap_or("").to_string(),
            }
        })
        .collect()
}

/// Consulta el estado actual del repositorio Git local (rama, remoto y cambios pendientes).
pub fn obtener_estado_git(ruta_raiz: &Path) -> EstadoGit {
    if ruta_raiz.as_os_str().is_empty() || !ruta_raiz.exists() {
        return EstadoGit::default();
    }

    let es_repo = comando_git(ruta_raiz)
        .args(["rev-parse", "--is-inside-work-tree"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if !es_repo {
        return EstadoGit::default();
    }

    let rama = comando_git(ruta_raiz)
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|r| !r.is_empty())
        .unwrap_or_else(|| "main".into());

    let tiene_remoto = comando_git(ruta_raiz)
        .args(["remote"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| !String::from_utf8_lossy(&o.stdout).trim().is_empty())
        .unwrap_or(false);

    let archivos: Vec<String> = comando_git(ruta_raiz)
        .args(["status", "--porcelain"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .map(|l| l.trim_end().to_string())
                .filter(|l| !l.is_empty())
                .collect()
        })
        .unwrap_or_default();

    let archivos_modificados = archivos.len();
    let vista_previa_archivos = archivos.into_iter().take(6).collect();

    EstadoGit {
        es_repositorio: true,
        rama,
        tiene_remoto,
        archivos_modificados,
        vista_previa_archivos,
    }
}

/// Ejecuta `git add -A`, `git commit -m` y opcionalmente `git push` en la carpeta local.
pub fn commitear_y_pushear_local(
    ruta_raiz: &Path,
    mensaje: &str,
    hacer_push: bool,
) -> ResultadoCommitGit {
    let estado = obtener_estado_git(ruta_raiz);
    if !estado.es_repositorio {
        return ResultadoCommitGit {
            commiteado: false,
            pusheado: false,
            hash: None,
            error: Some("La carpeta local no es un repositorio Git.".into()),
        };
    }

    if estado.archivos_modificados == 0 {
        return ResultadoCommitGit {
            commiteado: false,
            pusheado: false,
            hash: None,
            error: Some("No hay cambios pendientes para commitear.".into()),
        };
    }

    if let Err(err) = comando_git(ruta_raiz).args(["add", "-A"]).output() {
        return ResultadoCommitGit {
            commiteado: false,
            pusheado: false,
            hash: None,
            error: Some(format!("Error al ejecutar git add: {err}")),
        };
    }

    match comando_git(ruta_raiz)
        .args(["commit", "-m", mensaje])
        .output()
    {
        Ok(out) if out.status.success() => {}
        Ok(out) => {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let detalle = if !stderr.is_empty() { stderr } else { stdout };
            return ResultadoCommitGit {
                commiteado: false,
                pusheado: false,
                hash: None,
                error: Some(if detalle.is_empty() {
                    "Error al crear el commit.".into()
                } else {
                    detalle
                }),
            };
        }
        Err(err) => {
            return ResultadoCommitGit {
                commiteado: false,
                pusheado: false,
                hash: None,
                error: Some(format!("No se pudo ejecutar git commit: {err}")),
            };
        }
    }

    let hash = comando_git(ruta_raiz)
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty());

    if hacer_push && estado.tiene_remoto {
        match comando_git(ruta_raiz).args(["push"]).output() {
            Ok(out) if out.status.success() => {
                return ResultadoCommitGit {
                    commiteado: true,
                    pusheado: true,
                    hash,
                    error: None,
                };
            }
            Ok(out) => {
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let hash_txt = hash.clone().unwrap_or_default();
                return ResultadoCommitGit {
                    commiteado: true,
                    pusheado: false,
                    hash,
                    error: Some(format!(
                        "Commit {hash_txt} creado, pero falló git push: {stderr}"
                    )),
                };
            }
            Err(err) => {
                return ResultadoCommitGit {
                    commiteado: true,
                    pusheado: false,
                    hash,
                    error: Some(format!("Commit creado, pero falló git push: {err}")),
                };
            }
        }
    }

    ResultadoCommitGit {
        commiteado: true,
        pusheado: false,
        hash,
        error: None,
    }
}
