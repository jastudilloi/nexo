//! Almacenamiento seguro en disco para capturas de pantalla adjuntas a tickets.

use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use nexo_compartido::ticket::MAX_BYTES_ADJUNTO;
use std::path::{Component, Path, PathBuf};
use uuid::Uuid;

/// Resultado devuelto tras validar y persistir una captura en disco.
#[derive(Debug, Clone)]
pub struct CapturaGuardada {
    pub token_acceso: String,
    pub nombre_original: String,
    pub ruta_relativa: String,
    pub tipo_mime: String,
    pub tamano_bytes: i64,
}

/// Inspecciona los magic bytes del archivo para determinar su MIME real (`PNG`, `JPEG`, `WEBP`).
pub fn detectar_imagen_por_magic_bytes(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    const FIRMA_PNG: &[u8; 8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

    if bytes.len() >= FIRMA_PNG.len() && &bytes[..8] == FIRMA_PNG {
        return Some(("image/png", "png"));
    }
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some(("image/jpeg", "jpg"));
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some(("image/webp", "webp"));
    }
    None
}

/// Limpia el nombre original del archivo evitando rutas y caracteres problemáticos.
pub fn sanitizar_nombre_archivo(nombre: &str, extension: &str) -> String {
    let base = Path::new(nombre)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("captura");

    let limpio: String = base
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ' '))
        .take(100)
        .collect::<String>()
        .trim()
        .to_string();

    if limpio.is_empty() {
        format!("captura.{extension}")
    } else if limpio.contains('.') {
        limpio
    } else {
        format!("{limpio}.{extension}")
    }
}

/// Valida tamaño y magic bytes, y guarda la captura en `{ruta_base}/{ticket_id}/{uuid}.{ext}`.
pub async fn guardar_captura(
    ruta_base: &Path,
    ticket_id: i64,
    nombre_original: &str,
    bytes: &[u8],
) -> ResultadoDominio<CapturaGuardada> {
    if bytes.is_empty() {
        return Err(ErrorDominio::Validacion(
            "La captura adjunta está vacía.".into(),
        ));
    }
    if bytes.len() > MAX_BYTES_ADJUNTO {
        return Err(ErrorDominio::Validacion(format!(
            "Cada captura debe pesar como máximo {} MB.",
            MAX_BYTES_ADJUNTO / (1024 * 1024)
        )));
    }

    let (tipo_mime, extension) = detectar_imagen_por_magic_bytes(bytes).ok_or_else(|| {
        ErrorDominio::Validacion(
            "Formato de imagen no válido. Solo se permiten capturas PNG, JPG o WEBP.".into(),
        )
    })?;

    let carpeta_ticket = ruta_base.join(ticket_id.to_string());
    tokio::fs::create_dir_all(&carpeta_ticket)
        .await
        .map_err(|e| {
            ErrorDominio::Interno(format!("No se pudo preparar directorio del ticket: {e}"))
        })?;

    let id_archivo = Uuid::new_v4().to_string();
    let nombre_disco = format!("{id_archivo}.{extension}");
    let ruta_relativa = format!("{ticket_id}/{nombre_disco}");
    let ruta_absoluta = carpeta_ticket.join(&nombre_disco);

    tokio::fs::write(&ruta_absoluta, bytes).await.map_err(|e| {
        ErrorDominio::Interno(format!("No se pudo guardar la captura en disco: {e}"))
    })?;

    Ok(CapturaGuardada {
        token_acceso: Uuid::new_v4().to_string(),
        nombre_original: sanitizar_nombre_archivo(nombre_original, extension),
        ruta_relativa,
        tipo_mime: tipo_mime.to_string(),
        tamano_bytes: bytes.len() as i64,
    })
}

/// Lee los bytes de una captura verificando que la ruta relativa no salga de `ruta_base`.
pub async fn leer_captura(ruta_base: &Path, ruta_relativa: &str) -> ResultadoDominio<Vec<u8>> {
    let rel = Path::new(ruta_relativa);
    if rel.is_absolute() {
        return Err(ErrorDominio::Prohibido(
            "Ruta de adjunto no permitida.".into(),
        ));
    }

    let mut destino = PathBuf::from(ruta_base);
    for comp in rel.components() {
        match comp {
            Component::Normal(seg) => destino.push(seg),
            _ => return Err(ErrorDominio::Prohibido("Ruta de adjunto inválida.".into())),
        }
    }

    tokio::fs::read(&destino).await.map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            ErrorDominio::NoEncontrado("La captura solicitada no existe en almacenamiento.".into())
        } else {
            ErrorDominio::Interno(format!("Error al leer la captura: {e}"))
        }
    })
}

/// Limpia archivos recién escritos en caso de error al confirmar en base de datos.
pub async fn eliminar_capturas_silencioso(ruta_base: &Path, rutas_relativas: &[String]) {
    for ruta in rutas_relativas {
        let _ = tokio::fs::remove_file(ruta_base.join(ruta)).await;
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn detecta_magic_bytes_validos_e_invalidos() {
        assert_eq!(
            detectar_imagen_por_magic_bytes(&[
                0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00
            ]),
            Some(("image/png", "png"))
        );
        assert_eq!(
            detectar_imagen_por_magic_bytes(&[0xFF, 0xD8, 0xFF, 0xE0]),
            Some(("image/jpeg", "jpg"))
        );
        assert_eq!(
            detectar_imagen_por_magic_bytes(b"RIFF\x00\x00\x00\x00WEBP"),
            Some(("image/webp", "webp"))
        );
        assert_eq!(detectar_imagen_por_magic_bytes(b"texto plano"), None);
    }
}
