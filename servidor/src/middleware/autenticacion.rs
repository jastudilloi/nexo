//! Extractores Axum para verificar JWT, revocación inmediata, IP cliente y roles.

use crate::bd::usuarios;
use crate::errores::ErrorApi;
use crate::estado::EstadoServidor;
use crate::servicios::seguridad::{validar_token, ClaimsJwt};
use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use nexo_compartido::autenticacion::RolUsuario;
use nexo_compartido::errores::ErrorDominio;
use std::convert::Infallible;
use std::net::SocketAddr;

/// Extractor infalible de la dirección IP del cliente (TCP o cabecera proxy).
#[derive(Debug, Clone)]
pub struct IpCliente(pub String);

impl FromRequestParts<EstadoServidor> for IpCliente {
    type Rejection = Infallible;

    async fn from_request_parts(
        parts: &mut Parts,
        _estado: &EstadoServidor,
    ) -> Result<Self, Self::Rejection> {
        if let Some(ConnectInfo(addr)) = parts.extensions.get::<ConnectInfo<SocketAddr>>() {
            return Ok(Self(addr.ip().to_string()));
        }

        if let Some(xff) = parts
            .headers
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
        {
            if let Some(primera) = xff
                .split(',')
                .next()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                return Ok(Self(primera.to_string()));
            }
        }

        Ok(Self("local".into()))
    }
}

/// Extractor que exige un token Bearer válido y una cuenta activa para cualquier rol.
#[derive(Debug, Clone)]
pub struct UsuarioAutenticado(pub ClaimsJwt);

impl FromRequestParts<EstadoServidor> for UsuarioAutenticado {
    type Rejection = ErrorApi;

    async fn from_request_parts(
        parts: &mut Parts,
        estado: &EstadoServidor,
    ) -> Result<Self, Self::Rejection> {
        let cabecera = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| {
                ErrorApi(ErrorDominio::NoAutorizado(
                    "Falta cabecera de autorización Bearer.".into(),
                ))
            })?;

        let token = cabecera
            .strip_prefix("Bearer ")
            .or_else(|| cabecera.strip_prefix("bearer "))
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .ok_or_else(|| {
                ErrorApi(ErrorDominio::NoAutorizado(
                    "Formato de autorización Bearer inválido.".into(),
                ))
            })?;

        let claims = validar_token(&estado.config.jwt_secreto, token).map_err(ErrorApi)?;

        if let Some(usuario_id) = claims.usuario_id {
            let activo = usuarios::usuario_esta_activo(&estado.bd, usuario_id)
                .await
                .map_err(ErrorApi)?;
            if !activo {
                return Err(ErrorApi(ErrorDominio::Prohibido(
                    "Esta cuenta ha sido desactivada.".into(),
                )));
            }
        } else if estado.config.clave_oficina.is_none() {
            return Err(ErrorApi(ErrorDominio::Prohibido(
                "El acceso rápido por clave de oficina está deshabilitado.".into(),
            )));
        }

        Ok(Self(claims))
    }
}

/// Extractor que exige rol `administrador` (rechaza con `403` a usuarios de oficina).
#[derive(Debug, Clone)]
pub struct SoloAdministrador(pub ClaimsJwt);

impl FromRequestParts<EstadoServidor> for SoloAdministrador {
    type Rejection = ErrorApi;

    async fn from_request_parts(
        parts: &mut Parts,
        estado: &EstadoServidor,
    ) -> Result<Self, Self::Rejection> {
        let UsuarioAutenticado(claims) =
            UsuarioAutenticado::from_request_parts(parts, estado).await?;

        if claims.rol != RolUsuario::Administrador {
            return Err(ErrorApi(ErrorDominio::Prohibido(
                "Esta operación requiere permisos de administrador.".into(),
            )));
        }

        Ok(Self(claims))
    }
}
