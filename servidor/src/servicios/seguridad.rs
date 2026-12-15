//! Hashing de contraseñas con Argon2id y emisión/validación de tokens JWT.

use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use nexo_compartido::autenticacion::{RolUsuario, UsuarioPublico};
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use serde::{Deserialize, Serialize};

/// Claims firmados dentro del JWT emitido por `nexo-servidor`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaimsJwt {
    pub sub: String,
    pub usuario_id: Option<i64>,
    pub nombre_mostrar: String,
    pub area: String,
    pub rol: RolUsuario,
    pub exp: usize,
    pub iat: usize,
}

/// Genera un hash seguro Argon2id para almacenar la contraseña en SQLite.
pub fn hashear_contrasena(contrasena: &str) -> ResultadoDominio<String> {
    if contrasena.trim().chars().count() < 8 {
        return Err(ErrorDominio::Validacion(
            "La contraseña debe tener al menos 8 caracteres.".into(),
        ));
    }

    let sal = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(contrasena.as_bytes(), &sal)
        .map(|h| h.to_string())
        .map_err(|e| ErrorDominio::Interno(format!("No se pudo procesar la contraseña: {e}")))
}

/// Verifica una contraseña en texto plano frente a un hash Argon2id almacenado.
pub fn verificar_contrasena(contrasena: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(contrasena.as_bytes(), &parsed)
        .is_ok()
}

/// Emite un JWT firmado y devuelve `(token, expira_en_rfc3339)`.
pub fn emitir_token(
    secreto: &str,
    horas: i64,
    usuario: &UsuarioPublico,
) -> ResultadoDominio<(String, String)> {
    let ahora = Utc::now();
    let expira = ahora + Duration::hours(horas);

    let claims = ClaimsJwt {
        sub: usuario.usuario.clone(),
        usuario_id: if usuario.id > 0 {
            Some(usuario.id)
        } else {
            None
        },
        nombre_mostrar: usuario.nombre_mostrar.clone(),
        area: usuario.area.clone(),
        rol: usuario.rol,
        iat: ahora.timestamp().max(0) as usize,
        exp: expira.timestamp().max(0) as usize,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secreto.as_bytes()),
    )
    .map_err(|e| ErrorDominio::Interno(format!("No se pudo emitir el token de sesión: {e}")))?;

    Ok((token, expira.to_rfc3339()))
}

/// Compara dos slices de bytes en tiempo constante para evitar ataques de temporización.
pub fn comparar_en_tiempo_constante(a: &[u8], b: &[u8]) -> bool {
    let mut diff = a.len() ^ b.len();
    let max_len = a.len().max(b.len());
    for i in 0..max_len {
        let ba = if i < a.len() { a[i] } else { 0 };
        let bb = if i < b.len() { b[i] } else { 0 };
        diff |= std::hint::black_box((ba ^ bb) as usize);
    }
    diff == 0
}

/// Valida firma y vigencia de un JWT devolviendo sus claims.
pub fn validar_token(secreto: &str, token: &str) -> ResultadoDominio<ClaimsJwt> {
    let mut validacion = Validation::default();
    validacion.validate_exp = true;

    decode::<ClaimsJwt>(
        token,
        &DecodingKey::from_secret(secreto.as_bytes()),
        &validacion,
    )
    .map(|data| data.claims)
    .map_err(|_| ErrorDominio::NoAutorizado("Token de sesión inválido o expirado.".into()))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn comparacion_en_tiempo_constante_valida_casos() {
        assert!(comparar_en_tiempo_constante(
            b"ClaveSecreta",
            b"ClaveSecreta"
        ));
        assert!(comparar_en_tiempo_constante(b"", b""));
        assert!(!comparar_en_tiempo_constante(
            b"ClaveSecreta",
            b"ClaveSecretb"
        ));
        assert!(!comparar_en_tiempo_constante(b"Corta", b"CortaMasLarga"));
        assert!(!comparar_en_tiempo_constante(b"", b"a"));
    }

    #[test]
    fn rechaza_contrasena_menor_a_ocho_caracteres() {
        assert!(hashear_contrasena("1234567").is_err());
        assert!(hashear_contrasena("ClaveSegura1").is_ok());
    }
}
