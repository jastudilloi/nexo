//! Almacenamiento seguro de credenciales locales en el Administrador de Credenciales de Windows.

use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};

const CUENTA_GITHUB_TOKEN: &str = "github_token";

fn nombre_servicio() -> String {
    std::env::var("NEXO_KEYRING_SERVICIO")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "NexoDesktop".into())
}

/// Lee el `GITHUB_TOKEN` guardado en el almacén seguro del sistema operativo.
#[cfg(target_os = "windows")]
pub fn leer_token_github() -> ResultadoDominio<Option<String>> {
    let servicio = nombre_servicio();
    let entrada = keyring::Entry::new(&servicio, CUENTA_GITHUB_TOKEN).map_err(|e| {
        ErrorDominio::Interno(format!(
            "No se pudo acceder al almacén de credenciales: {e}"
        ))
    })?;

    match entrada.get_password() {
        Ok(valor) => {
            let limpio = valor.trim().to_string();
            if limpio.is_empty() {
                Ok(None)
            } else {
                Ok(Some(limpio))
            }
        }
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(ErrorDominio::Interno(format!(
            "No se pudo leer el token de GitHub del almacén seguro: {e}"
        ))),
    }
}

/// Guarda o elimina el `GITHUB_TOKEN` en el Administrador de Credenciales de Windows.
#[cfg(target_os = "windows")]
pub fn guardar_token_github(token: &str) -> ResultadoDominio<bool> {
    let servicio = nombre_servicio();
    let entrada = keyring::Entry::new(&servicio, CUENTA_GITHUB_TOKEN).map_err(|e| {
        ErrorDominio::Interno(format!(
            "No se pudo acceder al almacén de credenciales: {e}"
        ))
    })?;

    let limpio = token.trim();
    if limpio.is_empty() {
        match entrada.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(false),
            Err(e) => Err(ErrorDominio::Interno(format!(
                "No se pudo eliminar el token de GitHub del almacén seguro: {e}"
            ))),
        }
    } else {
        entrada.set_password(limpio).map_err(|e| {
            ErrorDominio::Interno(format!(
                "No se pudo guardar el token de GitHub en el almacén seguro: {e}"
            ))
        })?;
        Ok(true)
    }
}

#[cfg(not(target_os = "windows"))]
pub fn leer_token_github() -> ResultadoDominio<Option<String>> {
    Ok(None)
}

#[cfg(not(target_os = "windows"))]
pub fn guardar_token_github(_token: &str) -> ResultadoDominio<bool> {
    Err(ErrorDominio::Externo(
        "El almacén nativo de credenciales solo está habilitado en Windows.".into(),
    ))
}
