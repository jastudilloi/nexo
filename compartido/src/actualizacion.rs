//! Modelos compartidos para verificación y progreso de auto-actualización.

use serde::{Deserialize, Serialize};

/// Estado consultado de disponibilidad de nueva versión en GitHub Releases.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InfoActualizacion {
    pub disponible: bool,
    pub version_actual: String,
    pub version_nueva: Option<String>,
    pub notas: Option<String>,
    pub fecha_publicacion: Option<String>,
}

/// Progreso emitido por eventos Tauri durante descarga e instalación.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProgresoActualizacion {
    pub fase: String,
    pub descargados: u64,
    pub total: Option<u64>,
    pub porcentaje: Option<u8>,
}

/// Calcula el porcentaje de descarga acotado al rango 0..=100 cuando el total es conocido.
pub fn calcular_porcentaje(descargados: u64, total: Option<u64>) -> Option<u8> {
    match total {
        Some(t) if t > 0 => Some(((descargados.saturating_mul(100)) / t).min(100) as u8),
        _ => None,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn porcentaje_calcula_valores_esperados_y_limites() {
        assert_eq!(calcular_porcentaje(0, Some(1000)), Some(0));
        assert_eq!(calcular_porcentaje(500, Some(1000)), Some(50));
        assert_eq!(calcular_porcentaje(1500, Some(1000)), Some(100));
        assert_eq!(calcular_porcentaje(100, None), None);
        assert_eq!(calcular_porcentaje(100, Some(0)), None);
    }

    #[test]
    fn info_actualizacion_serializa_campos_esperados() {
        let info = InfoActualizacion {
            disponible: true,
            version_actual: "0.1.0".into(),
            version_nueva: Some("0.1.1".into()),
            notas: Some("Mejoras de rendimiento".into()),
            fecha_publicacion: Some("2026-12-11T10:30:00Z".into()),
        };

        let json = serde_json::to_value(&info).expect("Debe serializar InfoActualizacion");
        assert_eq!(json["disponible"], true);
        assert_eq!(json["version_actual"], "0.1.0");
        assert_eq!(json["version_nueva"], "0.1.1");
        assert_eq!(json["notas"], "Mejoras de rendimiento");
    }
}
