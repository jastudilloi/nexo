//! Operaciones CRUD locales de proyectos y seguimiento de sincronización pendiente.

use chrono::Utc;
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use nexo_compartido::proyecto::{
    validar_nombre_proyecto, validar_repositorio_github, ActualizarProyectoDto, AmbitoProyecto,
    CrearProyectoDto, EstadoProyecto, Proyecto,
};
use sqlx::{FromRow, SqlitePool};
use std::str::FromStr;
use uuid::Uuid;

#[derive(Debug, FromRow)]
struct FilaProyecto {
    id: i64,
    clave_sync: String,
    nombre: String,
    descripcion: String,
    version: String,
    estado: String,
    ambito: String,
    publicar_en_oficina: i64,
    url_produccion: String,
    ruta_local: String,
    repositorio_github: String,
    url_notebook_ia: String,
    agente_ia: String,
    fecha_limite: Option<String>,
    pendiente_sync: i64,
    notas_pendientes: Option<i64>,
    creado_en: String,
    actualizado_en: String,
}

impl TryFrom<FilaProyecto> for Proyecto {
    type Error = ErrorDominio;

    fn try_from(f: FilaProyecto) -> Result<Self, Self::Error> {
        Ok(Self {
            id: f.id,
            clave_sync: f.clave_sync,
            nombre: f.nombre,
            descripcion: f.descripcion,
            version: f.version,
            estado: EstadoProyecto::from_str(&f.estado)?,
            ambito: AmbitoProyecto::from_str(&f.ambito)?,
            publicar_en_oficina: f.publicar_en_oficina != 0,
            url_produccion: f.url_produccion,
            ruta_local: f.ruta_local,
            repositorio_github: f.repositorio_github,
            url_notebook_ia: f.url_notebook_ia,
            agente_ia: f.agente_ia,
            fecha_limite: f.fecha_limite,
            pendiente_sync: f.pendiente_sync != 0,
            notas_pendientes: f.notas_pendientes,
            creado_en: f.creado_en,
            actualizado_en: f.actualizado_en,
        })
    }
}

/// Lista todos los proyectos ordenados por última actualización, con conteo de notas pendientes.
pub async fn listar_proyectos(bd: &SqlitePool) -> ResultadoDominio<Vec<Proyecto>> {
    let filas = sqlx::query_as::<_, FilaProyecto>(
        "SELECT
            p.*,
            (SELECT COUNT(*) FROM notas n WHERE n.proyecto_id = p.id AND n.completada = 0) AS notas_pendientes
         FROM proyectos p
         ORDER BY p.actualizado_en DESC, p.id DESC",
    )
    .fetch_all(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al listar proyectos: {e}")))?;

    filas.into_iter().map(Proyecto::try_from).collect()
}

/// Obtiene un proyecto por su ID local.
pub async fn obtener_proyecto(bd: &SqlitePool, id: i64) -> ResultadoDominio<Option<Proyecto>> {
    let fila = sqlx::query_as::<_, FilaProyecto>(
        "SELECT
            p.*,
            (SELECT COUNT(*) FROM notas n WHERE n.proyecto_id = p.id AND n.completada = 0) AS notas_pendientes
         FROM proyectos p
         WHERE p.id = ?",
    )
    .bind(id)
    .fetch_optional(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al obtener proyecto: {e}")))?;

    fila.map(Proyecto::try_from).transpose()
}

/// Obtiene un proyecto por su `clave_sync` UUID.
pub async fn obtener_por_clave_sync(
    bd: &SqlitePool,
    clave_sync: &str,
) -> ResultadoDominio<Option<Proyecto>> {
    let fila = sqlx::query_as::<_, FilaProyecto>(
        "SELECT
            p.*,
            (SELECT COUNT(*) FROM notas n WHERE n.proyecto_id = p.id AND n.completada = 0) AS notas_pendientes
         FROM proyectos p
         WHERE p.clave_sync = ?",
    )
    .bind(clave_sync.trim())
    .fetch_optional(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al buscar proyecto por clave: {e}")))?;

    fila.map(Proyecto::try_from).transpose()
}

/// Crea un proyecto nuevo en SQLite local (100 % offline-first).
pub async fn crear_proyecto(bd: &SqlitePool, dto: &CrearProyectoDto) -> ResultadoDominio<Proyecto> {
    let nombre = validar_nombre_proyecto(&dto.nombre)?;
    let repo_github = validar_repositorio_github(&dto.repositorio_github)?;
    let version = if dto.version.trim().is_empty() {
        "v0.1.0".to_string()
    } else {
        dto.version.trim().to_string()
    };
    let clave_sync = Uuid::new_v4().to_string();
    let ahora = Utc::now().to_rfc3339();
    let fecha_limite = dto
        .fecha_limite
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let pendiente_sync = if dto.publicar_en_oficina && dto.estado == EstadoProyecto::Produccion {
        1
    } else {
        0
    };

    let res = sqlx::query(
        "INSERT INTO proyectos (
            clave_sync, nombre, descripcion, version, estado, ambito, publicar_en_oficina,
            url_produccion, ruta_local, repositorio_github, url_notebook_ia, agente_ia,
            fecha_limite, pendiente_sync, creado_en, actualizado_en
         ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&clave_sync)
    .bind(nombre)
    .bind(dto.descripcion.trim())
    .bind(version)
    .bind(dto.estado.como_str())
    .bind(dto.ambito.como_str())
    .bind(if dto.publicar_en_oficina { 1 } else { 0 })
    .bind(dto.url_produccion.trim())
    .bind(dto.ruta_local.trim())
    .bind(repo_github)
    .bind(dto.url_notebook_ia.trim())
    .bind(dto.agente_ia.trim())
    .bind(fecha_limite)
    .bind(pendiente_sync)
    .bind(&ahora)
    .bind(&ahora)
    .execute(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("No se pudo crear el proyecto: {e}")))?;

    obtener_proyecto(bd, res.last_insert_rowid())
        .await?
        .ok_or_else(|| ErrorDominio::Interno("No se pudo recuperar el proyecto creado.".into()))
}

/// Actualiza campos parciales de un proyecto local y marca `pendiente_sync` si impacta a oficina.
pub async fn actualizar_proyecto(
    bd: &SqlitePool,
    id: i64,
    dto: &ActualizarProyectoDto,
) -> ResultadoDominio<Proyecto> {
    let actual = obtener_proyecto(bd, id)
        .await?
        .ok_or_else(|| ErrorDominio::NoEncontrado("Proyecto no encontrado.".into()))?;

    let nombre = match &dto.nombre {
        Some(n) => validar_nombre_proyecto(n)?,
        None => actual.nombre.clone(),
    };
    let descripcion = dto
        .descripcion
        .as_deref()
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| actual.descripcion.clone());
    let version = dto
        .version
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| actual.version.clone());
    let estado = dto.estado.unwrap_or(actual.estado);
    let ambito = dto.ambito.unwrap_or(actual.ambito);
    let publicar_en_oficina = dto
        .publicar_en_oficina
        .unwrap_or(actual.publicar_en_oficina);
    let url_produccion = dto
        .url_produccion
        .as_deref()
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| actual.url_produccion.clone());
    let ruta_local = dto
        .ruta_local
        .as_deref()
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| actual.ruta_local.clone());
    let repositorio_github = match &dto.repositorio_github {
        Some(r) => validar_repositorio_github(r)?,
        None => actual.repositorio_github.clone(),
    };
    let url_notebook_ia = dto
        .url_notebook_ia
        .as_deref()
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| actual.url_notebook_ia.clone());
    let agente_ia = dto
        .agente_ia
        .as_deref()
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| actual.agente_ia.clone());
    let fecha_limite = match &dto.fecha_limite {
        Some(opt) => opt
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        None => actual.fecha_limite.clone(),
    };

    let estaba_publicado = actual.es_publicable_en_oficina();
    let queda_publicado = publicar_en_oficina && estado == EstadoProyecto::Produccion;
    let pendiente_sync = if actual.pendiente_sync || estaba_publicado || queda_publicado {
        1
    } else {
        0
    };
    let ahora = Utc::now().to_rfc3339();

    sqlx::query(
        "UPDATE proyectos SET
            nombre = ?, descripcion = ?, version = ?, estado = ?, ambito = ?,
            publicar_en_oficina = ?, url_produccion = ?, ruta_local = ?,
            repositorio_github = ?, url_notebook_ia = ?, agente_ia = ?,
            fecha_limite = ?, pendiente_sync = ?, actualizado_en = ?
         WHERE id = ?",
    )
    .bind(nombre)
    .bind(descripcion)
    .bind(version)
    .bind(estado.como_str())
    .bind(ambito.como_str())
    .bind(if publicar_en_oficina { 1 } else { 0 })
    .bind(url_produccion)
    .bind(ruta_local)
    .bind(repositorio_github)
    .bind(url_notebook_ia)
    .bind(agente_ia)
    .bind(fecha_limite)
    .bind(pendiente_sync)
    .bind(ahora)
    .bind(id)
    .execute(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al actualizar proyecto: {e}")))?;

    obtener_proyecto(bd, id)
        .await?
        .ok_or_else(|| ErrorDominio::Interno("Proyecto actualizado no encontrado.".into()))
}

/// Elimina un proyecto local (devuelve el proyecto previo para desactivar en VPS si estaba publicado).
pub async fn eliminar_proyecto(bd: &SqlitePool, id: i64) -> ResultadoDominio<Proyecto> {
    let previo = obtener_proyecto(bd, id)
        .await?
        .ok_or_else(|| ErrorDominio::NoEncontrado("Proyecto no encontrado.".into()))?;

    sqlx::query("DELETE FROM proyectos WHERE id = ?")
        .bind(id)
        .execute(bd)
        .await
        .map_err(|e| ErrorDominio::Interno(format!("Error al eliminar proyecto: {e}")))?;

    Ok(previo)
}

/// Lista los proyectos pendientes de sincronización o actualmente publicados en oficina.
pub async fn listar_para_sincronizar(bd: &SqlitePool) -> ResultadoDominio<Vec<Proyecto>> {
    let filas = sqlx::query_as::<_, FilaProyecto>(
        "SELECT p.*, NULL AS notas_pendientes
         FROM proyectos p
         WHERE p.pendiente_sync = 1
            OR (p.publicar_en_oficina = 1 AND p.estado = 'produccion')
         ORDER BY p.actualizado_en DESC",
    )
    .fetch_all(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al listar proyectos sincronizables: {e}")))?;

    filas.into_iter().map(Proyecto::try_from).collect()
}

/// Limpia la bandera `pendiente_sync` tras confirmar la sincronización con la VPS.
pub async fn marcar_sincronizado(bd: &SqlitePool, id: i64) -> ResultadoDominio<()> {
    sqlx::query("UPDATE proyectos SET pendiente_sync = 0 WHERE id = ?")
        .bind(id)
        .execute(bd)
        .await
        .map_err(|e| ErrorDominio::Interno(format!("Error al marcar sincronizado: {e}")))?;
    Ok(())
}
