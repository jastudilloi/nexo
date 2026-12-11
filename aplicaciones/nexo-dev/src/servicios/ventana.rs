//! Efectos nativos de ventana (Acrylic en Windows 11) e ícono dinámico.

use tauri::{image::Image, WebviewWindow};

/// Aplica translucidez nativa Acrylic en Windows 11 (o Vibrancy en macOS).
pub fn aplicar_efecto_acrylic(ventana: &WebviewWindow) {
    #[cfg(target_os = "windows")]
    {
        if let Err(err) = window_vibrancy::apply_acrylic(ventana, Some((10, 6, 8, 120))) {
            tracing::warn!("No se pudo aplicar efecto Acrylic nativo: {err}");
        }
    }

    #[cfg(target_os = "macos")]
    {
        use window_vibrancy::{apply_vibrancy, NSVisualEffectMaterial};
        let _ = apply_vibrancy(ventana, NSVisualEffectMaterial::HudWindow, None, None);
    }
}

/// Actualiza el ícono nativo de la ventana y barra de tareas a partir de bytes de imagen.
pub fn actualizar_icono_ventana(ventana: &WebviewWindow, bytes_imagen: &[u8]) {
    if let Ok(img) = Image::from_bytes(bytes_imagen) {
        if let Err(err) = ventana.set_icon(img) {
            tracing::warn!("No se pudo actualizar el ícono nativo de la ventana: {err}");
        }
    }
}
