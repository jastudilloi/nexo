//! Gestión de cuentas de administrador y usuarios de oficina en SQLite.

use crate::servicios::seguridad::hashear_contrasena;
use chrono::Utc;
use nexo_compartido::autenticacion::{
    ActualizarUsuarioOficinaDto, CrearUsuarioOficinaDto, RolUsuario, UsuarioPublico,
};
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use sqlx::{FromRow, SqlitePool};

#[derive(Debug, FromRow)]
struct FilaUsuario {
    id: i64,
    usuario: String,
    nombre_mostrar: String,
    area: String,
    rol: String,
    hash_contrasena: String,
    activo: i64,
    creado_en: String,
}

impl FilaUsuario {
    fn a_publico(&self) -> ResultadoDominio<UsuarioPublico> {
        let rol = match self.rol.as_str() {
            "administrador" => RolUsuario::Administrador,
            "oficina" => RolUsuario::Oficina,
            otro => {
                return Err(ErrorDominio::Interno(format!(
                    "Rol desconocido en base de datos: {otro}"
                )))
            }
        };

        Ok(UsuarioPublico {
            id: self.id,
            usuario: self.usuario.clone(),
            nombre_mostrar: self.nombre_mostrar.clone(),
            area: self.area.clone(),
            rol,
            activo: self.activo != 0,
            creado_en: self.creado_en.clone(),
        })
    }
}

/// Garantiza que exista al menos una cuenta de administrador al arrancar el servidor.
pub async fn asegurar_admin_inicial(
    bd: &SqlitePool,
    usuario_admin: &str,
    nombre_admin: &str,
    contrasena_admin: Option<&str>,
) -> ResultadoDominio<()> {
    let existentes: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM usuarios WHERE rol = 'administrador'")
            .fetch_one(bd)
            .await
            .map_err(|e| ErrorDominio::Interno(format!("Error al verificar admin inicial: {e}")))?;

    if existentes > 0 {
        return Ok(());
    }

    let clave = contrasena_admin
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            ErrorDominio::Validacion(
                "No existe administrador inicial y falta NEXO_ADMIN_CONTRASENA.".into(),
            )
        })?;

    let hash = hashear_contrasena(clave)?;
    let ahora = Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO usuarios (usuario, nombre_mostrar, area, rol, hash_contrasena, activo, creado_en)
         VALUES (?, ?, 'Desarrollo', 'administrador', ?, 1, ?)",
    )
    .bind(usuario_admin.trim())
    .bind(nombre_admin.trim())
    .bind(hash)
    .bind(ahora)
    .execute(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("No se pudo crear el administrador inicial: {e}")))?;

    Ok(())
}

/// Busca un usuario por nombre de cuenta y devuelve su perfil público y su hash Argon2id.
pub async fn buscar_por_usuario(
    bd: &SqlitePool,
    usuario: &str,
) -> ResultadoDominio<Option<(UsuarioPublico, String)>> {
    let fila = sqlx::query_as::<_, FilaUsuario>(
        "SELECT id, usuario, nombre_mostrar, area, rol, hash_contrasena, activo, creado_en
         FROM usuarios
         WHERE usuario = ? COLLATE NOCASE",
    )
    .bind(usuario.trim())
    .fetch_optional(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al buscar usuario: {e}")))?;

    match fila {
        Some(f) => {
            let publico = f.a_publico()?;
            Ok(Some((publico, f.hash_contrasena)))
        }
        None => Ok(None),
    }
}

/// Busca un usuario público por su ID numérico.
pub async fn buscar_por_id(bd: &SqlitePool, id: i64) -> ResultadoDominio<Option<UsuarioPublico>> {
    let fila = sqlx::query_as::<_, FilaUsuario>(
        "SELECT id, usuario, nombre_mostrar, area, rol, hash_contrasena, activo, creado_en
         FROM usuarios WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al consultar usuario: {e}")))?;

    fila.map(|f| f.a_publico()).transpose()
}

/// Verifica si una cuenta registrada sigue existiendo y activa en SQLite.
pub async fn usuario_esta_activo(bd: &SqlitePool, id: i64) -> ResultadoDominio<bool> {
    let activo = sqlx::query_scalar::<_, i64>("SELECT activo FROM usuarios WHERE id = ?")
        .bind(id)
        .fetch_optional(bd)
        .await
        .map_err(|e| {
            ErrorDominio::Interno(format!("Error al verificar estado del usuario: {e}"))
        })?;

    Ok(matches!(activo, Some(v) if v != 0))
}

/// Lista todas las cuentas de oficina registradas en el servidor.
pub async fn listar_usuarios_oficina(bd: &SqlitePool) -> ResultadoDominio<Vec<UsuarioPublico>> {
    let filas = sqlx::query_as::<_, FilaUsuario>(
        "SELECT id, usuario, nombre_mostrar, area, rol, hash_contrasena, activo, creado_en
         FROM usuarios
         WHERE rol = 'oficina'
         ORDER BY creado_en DESC, id DESC",
    )
    .fetch_all(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al listar usuarios de oficina: {e}")))?;

    filas.into_iter().map(|f| f.a_publico()).collect()
}

/// Registra un nuevo usuario de oficina validando unicidad y requisitos mínimos.
pub async fn crear_usuario_oficina(
    bd: &SqlitePool,
    dto: &CrearUsuarioOficinaDto,
) -> ResultadoDominio<UsuarioPublico> {
    let usuario_limpio = dto.usuario.trim().to_ascii_lowercase();
    if usuario_limpio.len() < 3
        || !usuario_limpio
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        return Err(ErrorDominio::Validacion(
            "El nombre de usuario debe tener al menos 3 caracteres alfanuméricos (o ., _, -)."
                .into(),
        ));
    }

    let nombre_limpio = dto.nombre_mostrar.trim();
    if nombre_limpio.is_empty() {
        return Err(ErrorDominio::Validacion(
            "El nombre visible del usuario es obligatorio.".into(),
        ));
    }

    let hash = hashear_contrasena(&dto.contrasena)?;
    let ahora = Utc::now().to_rfc3339();

    let res = sqlx::query(
        "INSERT INTO usuarios (usuario, nombre_mostrar, area, rol, hash_contrasena, activo, creado_en)
         VALUES (?, ?, ?, 'oficina', ?, 1, ?)",
    )
    .bind(&usuario_limpio)
    .bind(nombre_limpio)
    .bind(dto.area.trim())
    .bind(hash)
    .bind(ahora)
    .execute(bd)
    .await;

    let id = match res {
        Ok(r) => r.last_insert_rowid(),
        Err(sqlx::Error::Database(db_err)) if db_err.is_unique_violation() => {
            return Err(ErrorDominio::Conflicto(format!(
                "El usuario '{usuario_limpio}' ya existe."
            )));
        }
        Err(e) => {
            return Err(ErrorDominio::Interno(format!(
                "No se pudo crear el usuario de oficina: {e}"
            )));
        }
    };

    buscar_por_id(bd, id)
        .await?
        .ok_or_else(|| ErrorDominio::Interno("El usuario creado no pudo recuperarse.".into()))
}

/// Actualiza datos, estado activo o contraseña de un usuario de oficina existente.
pub async fn actualizar_usuario_oficina(
    bd: &SqlitePool,
    id: i64,
    dto: &ActualizarUsuarioOficinaDto,
) -> ResultadoDominio<UsuarioPublico> {
    let actual = sqlx::query_as::<_, FilaUsuario>(
        "SELECT id, usuario, nombre_mostrar, area, rol, hash_contrasena, activo, creado_en
         FROM usuarios WHERE id = ? AND rol = 'oficina'",
    )
    .bind(id)
    .fetch_optional(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al buscar usuario: {e}")))?
    .ok_or_else(|| ErrorDominio::NoEncontrado("Usuario de oficina no encontrado.".into()))?;

    let nombre_mostrar = match &dto.nombre_mostrar {
        Some(n) => {
            let limpio = n.trim();
            if limpio.is_empty() {
                return Err(ErrorDominio::Validacion(
                    "El nombre visible no puede estar vacío.".into(),
                ));
            }
            limpio.to_string()
        }
        None => actual.nombre_mostrar,
    };

    let area = dto
        .area
        .as_deref()
        .map(|a| a.trim().to_string())
        .unwrap_or(actual.area);

    let activo = dto
        .activo
        .map(|v| if v { 1 } else { 0 })
        .unwrap_or(actual.activo);

    let hash_contrasena = match &dto.nueva_contrasena {
        Some(pass) if !pass.trim().is_empty() => hashear_contrasena(pass)?,
        _ => actual.hash_contrasena,
    };

    sqlx::query(
        "UPDATE usuarios
         SET nombre_mostrar = ?, area = ?, activo = ?, hash_contrasena = ?
         WHERE id = ?",
    )
    .bind(nombre_mostrar)
    .bind(area)
    .bind(activo)
    .bind(hash_contrasena)
    .bind(id)
    .execute(bd)
    .await
    .map_err(|e| ErrorDominio::Interno(format!("Error al actualizar usuario: {e}")))?;

    buscar_por_id(bd, id)
        .await?
        .ok_or_else(|| ErrorDominio::Interno("El usuario actualizado no pudo recuperarse.".into()))
}
