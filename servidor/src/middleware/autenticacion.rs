//! Extractores Axum para verificar JWT y controlar acceso por rol.

use crate::errores::ErrorApi;
use crate::estado::EstadoServidor;
use crate::servicios::seguridad::{validar_token, ClaimsJwt};
use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use nexo_compartido::autenticacion::RolUsuario;
use nexo_compartido::errores::ErrorDominio;

/// Extractor que exige un token Bearer válido para cualquier rol (`administrador` u `oficina`).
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
