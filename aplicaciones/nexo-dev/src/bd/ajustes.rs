//! Persistencia de ajustes visuales (`ajustes.json`), configuración técnica y credenciales locales.

use crate::servicios::credenciales;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use chrono::Utc;
use nexo_compartido::ajustes::{
    acotar_opacidad, normalizar_triplete_rgb, sanitizar_widgets, widgets_por_defecto, AgenteIa,
    AjustesNexo, AjustesVisuales, ConfigVps, EstadoAjustes, WidgetTablero,
};
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use serde::Deserialize;
use sqlx::SqlitePool;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const CLAVE_COMANDO_IDE: &str = "comando_ide";
const CLAVE_WIDGETS: &str = "widgets_tablero";
const CLAVE_CONFIG_VPS: &str = "config_vps";
const CLAVE_GITHUB_TOKEN: &str = "github_token_local";
const CLAVE_URL_PUBLICA_VPS: &str = "url_publica_vps";

/// Payload parcial recibido desde la interfaz para actualizar ajustes.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ActualizarAjustesDto {
    pub idioma: Option<String>,
    pub acento_rgb: Option<String>,
    pub acento_suave_rgb: Option<String>,
    pub tinte_rgb: Option<String>,
    pub opacidad_fondo: Option<f32>,
    pub ruta_icono_personalizado: Option<String>,
    pub agente_ia_por_defecto: Option<AgenteIa>,
    pub nombre_agente_personalizado: Option<String>,
    pub url_agente_personalizado: Option<String>,
    pub comando_ide: Option<String>,
    pub widgets_tablero: Option<Vec<WidgetTablero>>,
    pub vps: Option<ConfigVps>,
}

/// Garantiza que exista `ajustes.json` en el directorio de datos local.
pub fn asegurar_archivo_ajustes_visuales(ruta_datos: &Path) -> ResultadoDominio<AjustesVisuales> {
    let ruta = ruta_datos.join("ajustes.json");
    if !ruta.exists() {
        let defecto = AjustesVisuales::default();
        escribir_ajustes_visuales(ruta_datos, &defecto)?;
        return Ok(defecto);
    }

    match std::fs::read_to_string(&ruta)
        .ok()
        .and_then(|txt| serde_json::from_str::<AjustesVisuales>(&txt).ok())
    {
        Some(v) => Ok(sanitizar_visuales(v)),
        None => {
            let defecto = AjustesVisuales::default();
            escribir_ajustes_visuales(ruta_datos, &defecto)?;
            Ok(defecto)
        }
    }
}

fn sanitizar_visuales(mut v: AjustesVisuales) -> AjustesVisuales {
    let defecto = AjustesVisuales::default();
    v.idioma = if v.idioma == "en" {
        "en".into()
    } else {
        "es".into()
    };
    v.acento_rgb = normalizar_triplete_rgb(&v.acento_rgb, &defecto.acento_rgb);
    v.acento_suave_rgb = normalizar_triplete_rgb(&v.acento_suave_rgb, &defecto.acento_suave_rgb);
    v.tinte_rgb = normalizar_triplete_rgb(&v.tinte_rgb, &defecto.tinte_rgb);
    v.opacidad_fondo = acotar_opacidad(v.opacidad_fondo);
    if !v.ruta_icono_personalizado.trim().is_empty()
        && !Path::new(v.ruta_icono_personalizado.trim()).exists()
    {
        v.ruta_icono_personalizado.clear();
    }
    v.nombre_agente_personalizado = v
        .nombre_agente_personalizado
        .trim()
        .chars()
        .take(60)
        .collect();
    v.url_agente_personalizado = v
        .url_agente_personalizado
        .trim()
        .chars()
        .take(500)
        .collect();
    v
}

fn escribir_ajustes_visuales(
    ruta_datos: &Path,
    visuales: &AjustesVisuales,
) -> ResultadoDominio<()> {
    std::fs::create_dir_all(ruta_datos)
        .map_err(|e| ErrorDominio::Interno(format!("No se pudo crear carpeta de ajustes: {e}")))?;
    let json = serde_json::to_string_pretty(visuales).map_err(|e| {
        ErrorDominio::Interno(format!("No se pudo serializar ajustes visuales: {e}"))
    })?;
    std::fs::write(ruta_datos.join("ajustes.json"), json)
        .map_err(|e| ErrorDominio::Interno(format!("No se pudo guardar ajustes.json: {e}")))
}

async fn leer_ajuste_bd(bd: &SqlitePool, clave: &str) -> ResultadoDominio<Option<String>> {
    sqlx::query_scalar::<_, String>("SELECT valor FROM ajustes WHERE clave = ?")
        .bind(clave)
        .fetch_optional(bd)
        .await
        .map_err(|e| ErrorDominio::Interno(format!("Error al leer ajuste '{clave}': {e}")))
}

async fn escribir_ajuste_bd(bd: &SqlitePool, clave: &str, valor: &str) -> ResultadoDominio<()> {
    let ahora = Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO ajustes (clave, valor, actualizado_en)
         VALUES (?, ?, ?)
         ON CONFLICT(clave) DO UPDATE SET
            valor = excluded.valor,
            actualizado_en = excluded.actualizado_en",
    )
    .bind(clave)
    .bind(valor)
    .bind(ahora)
    .execute(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al guardar ajuste '{clave}': {e}")))?;
    Ok(())
}

/// Obtiene el token local de GitHub desde el almacén seguro (migrando legado en SQLite si existe).
pub async fn obtener_token_github(bd: &SqlitePool) -> ResultadoDominio<Option<String>> {
    if let Some(seguro) = credenciales::leer_token_github()? {
        return Ok(Some(seguro));
    }

    if let Some(legado) = leer_ajuste_bd(bd, CLAVE_GITHUB_TOKEN).await? {
        let limpio = legado.trim().to_string();
        let _ = sqlx::query("DELETE FROM ajustes WHERE clave = ?")
            .bind(CLAVE_GITHUB_TOKEN)
            .execute(bd)
            .await;

        if !limpio.is_empty() {
            if credenciales::guardar_token_github(&limpio).is_ok() {
                return Ok(Some(limpio));
            }
            return Ok(Some(limpio));
        }
    }

    Ok(std::env::var("GITHUB_TOKEN")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty()))
}

/// Guarda o elimina el token personal de GitHub en el almacén seguro del sistema.
pub async fn guardar_token_github(bd: &SqlitePool, token: &str) -> ResultadoDominio<bool> {
    let guardado = credenciales::guardar_token_github(token)?;
    let _ = sqlx::query("DELETE FROM ajustes WHERE clave = ?")
        .bind(CLAVE_GITHUB_TOKEN)
        .execute(bd)
        .await;
    Ok(guardado)
}

/// Obtiene la URL pública opcional de la VPS para incrustar capturas en GitHub Issues.
pub async fn obtener_url_publica_vps(bd: &SqlitePool) -> ResultadoDominio<Option<String>> {
    let val = leer_ajuste_bd(bd, CLAVE_URL_PUBLICA_VPS).await?;
    Ok(val
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty()))
}

/// Guarda la URL pública opcional de la VPS para enlaces en GitHub Issues.
pub async fn guardar_url_publica_vps(bd: &SqlitePool, url: &str) -> ResultadoDominio<String> {
    let limpio = url.trim().trim_end_matches('/').to_string();
    escribir_ajuste_bd(bd, CLAVE_URL_PUBLICA_VPS, &limpio).await?;
    Ok(limpio)
}

/// Lee el comando de IDE configurado (o fallback `antigravity`).
pub async fn obtener_comando_ide(bd: &SqlitePool) -> ResultadoDominio<String> {
    if let Some(val) = leer_ajuste_bd(bd, CLAVE_COMANDO_IDE).await? {
        let limpio = val.trim().trim_matches('"').to_string();
        if !limpio.is_empty() {
            return Ok(limpio);
        }
    }
    Ok(std::env::var("IDE_COMMAND")
        .ok()
        .map(|s| s.trim().trim_matches('"').to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "antigravity".into()))
}

/// Lee la configuración de conexión VPS.
pub async fn obtener_config_vps(bd: &SqlitePool) -> ResultadoDominio<ConfigVps> {
    if let Some(json) = leer_ajuste_bd(bd, CLAVE_CONFIG_VPS).await? {
        if let Ok(cfg) = serde_json::from_str::<ConfigVps>(&json) {
            return Ok(cfg);
        }
    }
    Ok(ConfigVps::default())
}

/// Guarda la configuración de conexión VPS en SQLite local.
pub async fn guardar_config_vps(bd: &SqlitePool, cfg: &ConfigVps) -> ResultadoDominio<()> {
    let limpio = ConfigVps {
        url_servidor: cfg.url_servidor.trim().trim_end_matches('/').to_string(),
        habilitada: cfg.habilitada,
        usuario_admin: cfg.usuario_admin.trim().to_string(),
    };
    let json = serde_json::to_string(&limpio).map_err(|e| {
        ErrorDominio::Interno(format!("No se pudo serializar configuración VPS: {e}"))
    })?;
    escribir_ajuste_bd(bd, CLAVE_CONFIG_VPS, &json).await
}

/// Lee el estado completo de ajustes combinando `ajustes.json` y SQLite local.
pub async fn obtener_estado_ajustes(
    bd: &SqlitePool,
    ruta_datos: &Path,
) -> ResultadoDominio<EstadoAjustes> {
    let visuales = asegurar_archivo_ajustes_visuales(ruta_datos)?;
    let comando_ide = obtener_comando_ide(bd).await?;
    let widgets_tablero = match leer_ajuste_bd(bd, CLAVE_WIDGETS).await? {
        Some(raw) => serde_json::from_str::<Vec<WidgetTablero>>(&raw)
            .map(sanitizar_widgets)
            .unwrap_or_else(|_| widgets_por_defecto()),
        None => widgets_por_defecto(),
    };
    let vps = obtener_config_vps(bd).await?;
    let tiene_icono_personalizado = !visuales.ruta_icono_personalizado.is_empty()
        && Path::new(&visuales.ruta_icono_personalizado).exists();
    let github_configurado = obtener_token_github(bd).await?.is_some();

    Ok(EstadoAjustes {
        ajustes: AjustesNexo {
            visuales,
            comando_ide,
            widgets_tablero,
            vps,
        },
        tiene_icono_personalizado,
        version_icono: marca_temporal_segundos(),
        github_configurado,
    })
}

/// Aplica cambios parciales en los ajustes persistentes.
pub async fn actualizar_ajustes(
    bd: &SqlitePool,
    ruta_datos: &Path,
    dto: ActualizarAjustesDto,
) -> ResultadoDominio<EstadoAjustes> {
    if let Some(ide) = &dto.comando_ide {
        let limpio = ide.trim().trim_matches('"');
        let valor = if limpio.is_empty() {
            "antigravity"
        } else {
            limpio
        };
        escribir_ajuste_bd(bd, CLAVE_COMANDO_IDE, valor).await?;
    }

    if let Some(widgets) = dto.widgets_tablero {
        let sanitizados = sanitizar_widgets(widgets);
        let json = serde_json::to_string(&sanitizados)
            .map_err(|e| ErrorDominio::Interno(format!("No se pudo serializar widgets: {e}")))?;
        escribir_ajuste_bd(bd, CLAVE_WIDGETS, &json).await?;
    }

    if let Some(vps) = &dto.vps {
        guardar_config_vps(bd, vps).await?;
    }

    let mut actuales = asegurar_archivo_ajustes_visuales(ruta_datos)?;
    if let Some(idioma) = dto.idioma {
        actuales.idioma = idioma;
    }
    if let Some(acento) = dto.acento_rgb {
        actuales.acento_rgb = acento;
    }
    if let Some(suave) = dto.acento_suave_rgb {
        actuales.acento_suave_rgb = suave;
    }
    if let Some(tinte) = dto.tinte_rgb {
        actuales.tinte_rgb = tinte;
    }
    if let Some(opacidad) = dto.opacidad_fondo {
        actuales.opacidad_fondo = opacidad;
    }
    if let Some(ruta_icono) = dto.ruta_icono_personalizado {
        actuales.ruta_icono_personalizado = ruta_icono;
    }
    if let Some(agente) = dto.agente_ia_por_defecto {
        actuales.agente_ia_por_defecto = agente;
    }
    if let Some(nombre_agente) = dto.nombre_agente_personalizado {
        actuales.nombre_agente_personalizado = nombre_agente;
    }
    if let Some(url_agente) = dto.url_agente_personalizado {
        actuales.url_agente_personalizado = url_agente;
    }

    let sanitizados = sanitizar_visuales(actuales);
    escribir_ajustes_visuales(ruta_datos, &sanitizados)?;

    obtener_estado_ajustes(bd, ruta_datos).await
}

/// Guarda un ícono personalizado codificado en base64 DataURL dentro de `%APPDATA%\Nexo`.
pub async fn guardar_icono_personalizado(
    bd: &SqlitePool,
    ruta_datos: &Path,
    _nombre_archivo: &str,
    data_url: &str,
) -> ResultadoDominio<(EstadoAjustes, Vec<u8>)> {
    let (cabecera, b64) = data_url
        .trim()
        .split_once(",")
        .ok_or_else(|| ErrorDominio::Validacion("Formato de imagen DataURL no válido.".into()))?;
    if !cabecera.starts_with("data:image/") || !cabecera.contains(";base64") {
        return Err(ErrorDominio::Validacion(
            "La imagen debe enviarse como DataURL base64 válida.".into(),
        ));
    }

    let bytes = BASE64
        .decode(b64.trim())
        .map_err(|_| ErrorDominio::Validacion("No se pudo decodificar la imagen base64.".into()))?;
    if bytes.is_empty() || bytes.len() > 8 * 1024 * 1024 {
        return Err(ErrorDominio::Validacion(
            "La imagen debe pesar entre 1 byte y 8 MB.".into(),
        ));
    }

    let ext = detectar_extension_icono_por_magic_bytes(&bytes).ok_or_else(|| {
        ErrorDominio::Validacion(
            "El archivo no es una imagen válida (.png, .jpg, .webp o .ico).".into(),
        )
    })?;

    limpiar_iconos_existentes(ruta_datos);
    let destino = ruta_datos.join(format!("icono-personalizado.{ext}"));
    std::fs::write(&destino, &bytes)
        .map_err(|e| ErrorDominio::Interno(format!("No se pudo guardar el ícono: {e}")))?;

    let mut visuales = asegurar_archivo_ajustes_visuales(ruta_datos)?;
    visuales.ruta_icono_personalizado = destino.to_string_lossy().to_string();
    escribir_ajustes_visuales(ruta_datos, &visuales)?;

    let estado = obtener_estado_ajustes(bd, ruta_datos).await?;
    Ok((estado, bytes))
}

/// Lee el ícono personalizado guardado como DataURL base64 para mostrarlo en el header.
pub fn leer_icono_personalizado_data_url(ruta_datos: &Path) -> ResultadoDominio<Option<String>> {
    let visuales = asegurar_archivo_ajustes_visuales(ruta_datos)?;
    if visuales.ruta_icono_personalizado.trim().is_empty() {
        return Ok(None);
    }
    let ruta = PathBuf::from(&visuales.ruta_icono_personalizado);
    if !ruta.exists() {
        return Ok(None);
    }
    let bytes = std::fs::read(&ruta)
        .map_err(|e| ErrorDominio::Interno(format!("No se pudo leer el ícono: {e}")))?;
    let mime = match ruta
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("ico") => "image/x-icon",
        _ => "image/png",
    };

    Ok(Some(format!("data:{mime};base64,{}", BASE64.encode(bytes))))
}

/// Restablece los ajustes visuales e IDE a sus valores de fábrica (mantiene proyectos y notas).
pub async fn restablecer_ajustes(
    bd: &SqlitePool,
    ruta_datos: &Path,
) -> ResultadoDominio<EstadoAjustes> {
    limpiar_iconos_existentes(ruta_datos);
    let _ = sqlx::query("DELETE FROM ajustes WHERE clave IN (?, ?)")
        .bind(CLAVE_COMANDO_IDE)
        .bind(CLAVE_WIDGETS)
        .execute(bd)
        .await;
    escribir_ajustes_visuales(ruta_datos, &AjustesVisuales::default())?;
    obtener_estado_ajustes(bd, ruta_datos).await
}

fn limpiar_iconos_existentes(ruta_datos: &Path) {
    if let Ok(entradas) = std::fs::read_dir(ruta_datos) {
        for entrada in entradas.flatten() {
            if let Some(nombre) = entrada.file_name().to_str() {
                if nombre.starts_with("icono-personalizado") {
                    let _ = std::fs::remove_file(entrada.path());
                }
            }
        }
    }
}

fn detectar_extension_icono_por_magic_bytes(bytes: &[u8]) -> Option<&'static str> {
    const FIRMA_PNG: &[u8; 8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

    if bytes.len() >= FIRMA_PNG.len() && &bytes[..8] == FIRMA_PNG {
        return Some("png");
    }
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("jpg");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }
    if bytes.len() >= 4 && bytes[..4] == [0x00, 0x00, 0x01, 0x00] {
        return Some("ico");
    }
    None
}

fn marca_temporal_segundos() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
