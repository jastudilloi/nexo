//! Comandos Tauri para construir el grafo interactivo de dependencias locales.

use crate::bd::proyectos;
use crate::estado::EstadoLocal;
use crate::servicios::grafo::{self, GrafoDependencias};
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use std::path::Path;
use tauri::State;

#[tauri::command]
pub async fn construir_grafo_dependencias(
    estado: State<'_, EstadoLocal>,
    proyecto_id: i64,
) -> ResultadoDominio<GrafoDependencias> {
    let proyecto = proyectos::obtener_proyecto(&estado.bd, proyecto_id)
        .await?
        .ok_or_else(|| ErrorDominio::NoEncontrado("Proyecto no encontrado.".into()))?;

    let ruta = proyecto.ruta_local.trim();
    if ruta.is_empty() {
        return Ok(GrafoDependencias::default());
    }

    grafo::construir_grafo_dependencias(Path::new(ruta))
}
