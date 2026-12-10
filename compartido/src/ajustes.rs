//! Configuración visual Liquid Glass, widgets del tablero, agentes IA y conexión VPS.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Identificadores válidos para los widgets modulares del tablero principal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IdWidgetTablero {
    Metricas,
    Pulso,
    NotasAntiguas,
    Calendario,
    CapturaRapida,
    UltimasReleases,
    ReposGithub,
    ProyectosRecientes,
    TicketsOficina,
}

/// Orden estándar de todos los widgets disponibles en el tablero.
pub const TODOS_LOS_WIDGETS: &[IdWidgetTablero] = &[
    IdWidgetTablero::Metricas,
    IdWidgetTablero::Pulso,
    IdWidgetTablero::NotasAntiguas,
    IdWidgetTablero::Calendario,
    IdWidgetTablero::CapturaRapida,
    IdWidgetTablero::UltimasReleases,
    IdWidgetTablero::ReposGithub,
    IdWidgetTablero::ProyectosRecientes,
    IdWidgetTablero::TicketsOficina,
];

/// Configuración de visibilidad y posición de un widget del tablero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetTablero {
    pub id: IdWidgetTablero,
    pub visible: bool,
}

/// Agentes de IA preconfigurados disponibles para asociar a un proyecto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AgenteIa {
    #[default]
    Gemini,
    Claude,
    Chatgpt,
    Cursor,
    Copilot,
    Personalizado,
}

/// Parámetros de conexión opcional hacia el servidor VPS de la empresa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ConfigVps {
    #[serde(default)]
    pub url_servidor: String,
    #[serde(default)]
    pub habilitada: bool,
    #[serde(default)]
    pub usuario_admin: String,
}

/// Ajustes visuales y de branding persistidos en `ajustes.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AjustesVisuales {
    pub idioma: String,
    pub acento_rgb: String,
    pub acento_suave_rgb: String,
    pub tinte_rgb: String,
    pub opacidad_fondo: f32,
    pub ruta_icono_personalizado: String,
    pub agente_ia_por_defecto: AgenteIa,
    pub nombre_agente_personalizado: String,
    pub url_agente_personalizado: String,
}

impl Default for AjustesVisuales {
    fn default() -> Self {
        Self {
            idioma: "es".into(),
            acento_rgb: "220, 38, 38".into(),
            acento_suave_rgb: "244, 63, 94".into(),
            tinte_rgb: tint_por_defecto(),
            opacidad_fondo: 0.52,
            ruta_icono_personalizado: String::new(),
            agente_ia_por_defecto: AgenteIa::Gemini,
            nombre_agente_personalizado: String::new(),
            url_agente_personalizado: String::new(),
        }
    }
}

fn tint_por_defecto() -> String {
    "10, 6, 8".into()
}

/// Conjunto completo de configuración de la aplicación `Nexo.exe`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AjustesNexo {
    #[serde(flatten)]
    pub visuales: AjustesVisuales,
    pub comando_ide: String,
    pub widgets_tablero: Vec<WidgetTablero>,
    pub vps: ConfigVps,
}

impl Default for AjustesNexo {
    fn default() -> Self {
        Self {
            visuales: AjustesVisuales::default(),
            comando_ide: "antigravity".into(),
            widgets_tablero: widgets_por_defecto(),
            vps: ConfigVps::default(),
        }
    }
}

/// Estado completo devuelto a la interfaz al consultar o actualizar ajustes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EstadoAjustes {
    pub ajustes: AjustesNexo,
    pub tiene_icono_personalizado: bool,
    pub version_icono: u64,
    pub github_configurado: bool,
}

/// Devuelve la lista predeterminada de widgets con su visibilidad inicial.
pub fn widgets_por_defecto() -> Vec<WidgetTablero> {
    TODOS_LOS_WIDGETS
        .iter()
        .map(|&id| WidgetTablero {
            id,
            visible: id != IdWidgetTablero::ReposGithub,
        })
        .collect()
}

/// Normaliza una cadena RGB `"r, g, b"` acotando cada canal al rango `0..=255`.
pub fn normalizar_triplete_rgb(valor: &str, respaldo: &str) -> String {
    let canales: Vec<u8> = valor
        .split(',')
        .filter_map(|parte| parte.trim().parse::<i32>().ok())
        .map(|n| n.clamp(0, 255) as u8)
        .collect();

    if canales.len() == 3 {
        format!("{}, {}, {}", canales[0], canales[1], canales[2])
    } else {
        respaldo.to_string()
    }
}

/// Acota la opacidad del fondo translúcido al rango soportado `0.20..=0.90`.
pub fn acotar_opacidad(valor: f32) -> f32 {
    if !valor.is_finite() {
        return 0.52;
    }
    let acotado = valor.clamp(0.20, 0.90);
    (acotado * 100.0).round() / 100.0
}

/// Elimina duplicados y garantiza que todos los widgets del sistema estén presentes.
pub fn sanitizar_widgets(entrada: Vec<WidgetTablero>) -> Vec<WidgetTablero> {
    let mut vistos = HashSet::new();
    let mut resultado = Vec::with_capacity(TODOS_LOS_WIDGETS.len());

    for widget in entrada {
        if vistos.insert(widget.id) {
            resultado.push(widget);
        }
    }

    for &id in TODOS_LOS_WIDGETS {
        if vistos.insert(id) {
            resultado.push(WidgetTablero {
                id,
                visible: id != IdWidgetTablero::ReposGithub,
            });
        }
    }

    resultado
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn normaliza_rgb_y_opacidad() {
        assert_eq!(
            normalizar_triplete_rgb("300, -5, 128", "0, 0, 0"),
            "255, 0, 128"
        );
        assert_eq!(normalizar_triplete_rgb("invalido", "10, 6, 8"), "10, 6, 8");
        assert_eq!(acotar_opacidad(0.05), 0.20);
        assert_eq!(acotar_opacidad(1.5), 0.90);
        assert_eq!(acotar_opacidad(f32::NAN), 0.52);
    }

    #[test]
    fn sanitiza_widgets_sin_duplicados_y_completos() {
        let entrada = vec![
            WidgetTablero {
                id: IdWidgetTablero::TicketsOficina,
                visible: false,
            },
            WidgetTablero {
                id: IdWidgetTablero::TicketsOficina,
                visible: true,
            },
        ];
        let resultado = sanitizar_widgets(entrada);
        assert_eq!(resultado.len(), TODOS_LOS_WIDGETS.len());
        assert_eq!(resultado[0].id, IdWidgetTablero::TicketsOficina);
        assert!(!resultado[0].visible);
    }
}
