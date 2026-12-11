//! Comandos Tauri para gestión local y sincronización selectiva de proyectos.

use crate::bd::{notas, proyectos};
use crate::estado::EstadoLocal;
use crate::servicios::cliente_vps;
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use nexo_compartido::nota::Nota;
use nexo_compartido::proyecto::{ActualizarProyectoDto, CrearProyectoDto, Proyecto};
use serde::Serialize;
use tauri::State;

/// Proyecto junto con su lista ordenada de notas técnicas.
#[derive(Debug, Clone, Serialize)]
pub struct ProyectoConNotas {
    #[serde(flatten)]
    pub proyecto: Proyecto,
    pub notas: Vec<Nota>,
}

#[tauri::command]
pub async fn listar_proyectos(estado: State<'_, EstadoLocal>) -> ResultadoDominio<Vec<Proyecto>> {
    proyectos::listar_proyectos(&estado.bd).await
}

#[tauri::command]
pub async fn obtener_proyecto(
    estado: State<'_, EstadoLocal>,
    id: i64,
) -> ResultadoDominio<ProyectoConNotas> {
    let proyecto = proyectos::obtener_proyecto(&estado.bd, id)
        .await?
        .ok_or_else(|| ErrorDominio::NoEncontrado("Proyecto no encontrado.".into()))?;
    let lista_notas = notas::listar_notas_proyecto(&estado.bd, id).await?;

    Ok(ProyectoConNotas {
        proyecto,
        notas: lista_notas,
    })
}

#[tauri::command]
pub async fn crear_proyecto(
    estado: State<'_, EstadoLocal>,
    dto: CrearProyectoDto,
) -> ResultadoDominio<Proyecto> {
    let creado = proyectos::crear_proyecto(&estado.bd, &dto).await?;
    if creado.es_publicable_en_oficina() {
        let estado_clon = estado.inner().clone();
        let proyecto_clon = creado.clone();
        tauri::async_runtime::spawn(async move {
            let _ = cliente_vps::sincronizar_proyecto(&estado_clon, &proyecto_clon).await;
        });
    }
    Ok(creado)
}

#[tauri::command]
pub async fn actualizar_proyecto(
    estado: State<'_, EstadoLocal>,
    id: i64,
    dto: ActualizarProyectoDto,
) -> ResultadoDominio<Proyecto> {
    let actualizado = proyectos::actualizar_proyecto(&estado.bd, id, &dto).await?;
    if actualizado.pendiente_sync {
        let estado_clon = estado.inner().clone();
        let proyecto_clon = actualizado.clone();
        tauri::async_runtime::spawn(async move {
            let _ = cliente_vps::sincronizar_proyecto(&estado_clon, &proyecto_clon).await;
        });
    }
    Ok(actualizado)
}

#[tauri::command]
pub async fn eliminar_proyecto(estado: State<'_, EstadoLocal>, id: i64) -> ResultadoDominio<()> {
    let previo = proyectos::eliminar_proyecto(&estado.bd, id).await?;
    if previo.publicar_en_oficina {
        let estado_clon = estado.inner().clone();
        let clave = previo.clave_sync;
        tauri::async_runtime::spawn(async move {
            cliente_vps::desactivar_proyecto_eliminado(&estado_clon, &clave).await;
        });
    }
    Ok(())
}
