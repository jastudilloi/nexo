//! Rutas de autenticación y administración de cuentas de oficina.

use crate::bd::usuarios;
use crate::errores::ErrorApi;
use crate::estado::EstadoServidor;
use crate::middleware::autenticacion::{IpCliente, SoloAdministrador, UsuarioAutenticado};
use crate::servicios::seguridad::{
    comparar_en_tiempo_constante, emitir_token, verificar_contrasena,
};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use chrono::Utc;
use nexo_compartido::autenticacion::{
    ActualizarUsuarioOficinaDto, CrearUsuarioOficinaDto, RespuestaSesion, RolUsuario,
    SolicitudAccesoOficina, SolicitudLogin, UsuarioPublico,
};
use nexo_compartido::errores::ErrorDominio;

/// Registra las rutas de autenticación y gestión de usuarios.
pub fn enrutador() -> Router<EstadoServidor> {
    Router::new()
        .route("/api/auth/login", post(iniciar_sesion))
        .route("/api/auth/acceso-oficina", post(acceso_rapido_oficina))
        .route("/api/auth/yo", get(perfil_actual))
        .route(
            "/api/admin/usuarios",
            get(listar_usuarios_oficina).post(crear_usuario_oficina),
        )
        .route(
            "/api/admin/usuarios/{id}",
            patch(actualizar_usuario_oficina),
        )
}

async fn iniciar_sesion(
    State(estado): State<EstadoServidor>,
    IpCliente(ip): IpCliente,
    Json(cuerpo): Json<SolicitudLogin>,
) -> Result<Json<RespuestaSesion>, ErrorApi> {
    estado.limitador_auth.verificar_disponible(&ip)?;

    let usuario_limpio = cuerpo.usuario.trim();
    if usuario_limpio.is_empty() || cuerpo.contrasena.is_empty() {
        return Err(ErrorApi(ErrorDominio::Validacion(
            "Debes ingresar usuario y contraseña.".into(),
        )));
    }

    let Some((usuario, hash)) = usuarios::buscar_por_usuario(&estado.bd, usuario_limpio).await?
    else {
        estado.limitador_auth.registrar_fallo(&ip);
        return Err(ErrorApi(ErrorDominio::NoAutorizado(
            "Credenciales inválidas.".into(),
        )));
    };

    // Verificar contraseña antes de revelar si la cuenta está desactivada (anti-enumeración).
    if !verificar_contrasena(&cuerpo.contrasena, &hash) {
        estado.limitador_auth.registrar_fallo(&ip);
        return Err(ErrorApi(ErrorDominio::NoAutorizado(
            "Credenciales inválidas.".into(),
        )));
    }

    if !usuario.activo {
        estado.limitador_auth.registrar_fallo(&ip);
        return Err(ErrorApi(ErrorDominio::Prohibido(
            "Esta cuenta se encuentra desactivada.".into(),
        )));
    }

    estado.limitador_auth.limpiar(&ip);

    let (token, expira_en) = emitir_token(
        &estado.config.jwt_secreto,
        estado.config.jwt_horas,
        &usuario,
    )?;

    Ok(Json(RespuestaSesion {
        token,
        expira_en,
        usuario,
    }))
}

async fn acceso_rapido_oficina(
    State(estado): State<EstadoServidor>,
    IpCliente(ip): IpCliente,
    Json(cuerpo): Json<SolicitudAccesoOficina>,
) -> Result<Json<RespuestaSesion>, ErrorApi> {
    estado.limitador_auth.verificar_disponible(&ip)?;

    let clave_esperada = estado.config.clave_oficina.as_deref().ok_or_else(|| {
        ErrorApi(ErrorDominio::Prohibido(
            "El acceso rápido por clave de oficina está deshabilitado.".into(),
        ))
    })?;

    if !comparar_en_tiempo_constante(
        cuerpo.clave_oficina.trim().as_bytes(),
        clave_esperada.as_bytes(),
    ) {
        estado.limitador_auth.registrar_fallo(&ip);
        return Err(ErrorApi(ErrorDominio::NoAutorizado(
            "Clave de oficina incorrecta.".into(),
        )));
    }

    let nombre = cuerpo.nombre_mostrar.trim();
    if nombre.len() < 2 {
        return Err(ErrorApi(ErrorDominio::Validacion(
            "Ingresa tu nombre para identificarte en los tickets.".into(),
        )));
    }

    estado.limitador_auth.limpiar(&ip);

    let usuario = UsuarioPublico {
        id: 0,
        usuario: format!("oficina:{}", nombre.to_ascii_lowercase().replace(' ', "_")),
        nombre_mostrar: nombre.to_string(),
        area: cuerpo.area.trim().to_string(),
        rol: RolUsuario::Oficina,
        activo: true,
        creado_en: Utc::now().to_rfc3339(),
    };

    let (token, expira_en) = emitir_token(
        &estado.config.jwt_secreto,
        estado.config.jwt_horas,
        &usuario,
    )?;

    Ok(Json(RespuestaSesion {
        token,
        expira_en,
        usuario,
    }))
}

async fn perfil_actual(
    State(estado): State<EstadoServidor>,
    UsuarioAutenticado(claims): UsuarioAutenticado,
) -> Result<Json<UsuarioPublico>, ErrorApi> {
    if let Some(id) = claims.usuario_id {
        if let Some(usuario) = usuarios::buscar_por_id(&estado.bd, id).await? {
            if !usuario.activo {
                return Err(ErrorApi(ErrorDominio::Prohibido(
                    "Esta cuenta ha sido desactivada.".into(),
                )));
            }
            return Ok(Json(usuario));
        }
    }

    Ok(Json(UsuarioPublico {
        id: 0,
        usuario: claims.sub,
        nombre_mostrar: claims.nombre_mostrar,
        area: claims.area,
        rol: claims.rol,
        activo: true,
        creado_en: String::new(),
    }))
}

async fn listar_usuarios_oficina(
    State(estado): State<EstadoServidor>,
    SoloAdministrador(_admin): SoloAdministrador,
) -> Result<Json<Vec<UsuarioPublico>>, ErrorApi> {
    let lista = usuarios::listar_usuarios_oficina(&estado.bd).await?;
    Ok(Json(lista))
}

async fn crear_usuario_oficina(
    State(estado): State<EstadoServidor>,
    SoloAdministrador(_admin): SoloAdministrador,
    Json(dto): Json<CrearUsuarioOficinaDto>,
) -> Result<(StatusCode, Json<UsuarioPublico>), ErrorApi> {
    let creado = usuarios::crear_usuario_oficina(&estado.bd, &dto).await?;
    Ok((StatusCode::CREATED, Json(creado)))
}

async fn actualizar_usuario_oficina(
    State(estado): State<EstadoServidor>,
    SoloAdministrador(_admin): SoloAdministrador,
    Path(id): Path<i64>,
    Json(dto): Json<ActualizarUsuarioOficinaDto>,
) -> Result<Json<UsuarioPublico>, ErrorApi> {
    let actualizado = usuarios::actualizar_usuario_oficina(&estado.bd, id, &dto).await?;
    Ok(Json(actualizado))
}
