//! Modelos de autenticación, roles y administración de usuarios entre VPS y clientes.

use serde::{Deserialize, Serialize};

/// Rol de acceso dentro del servidor VPS de Nexo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RolUsuario {
    Administrador,
    Oficina,
}

impl RolUsuario {
    /// Representación textual persistida en SQLite.
    pub fn como_str(&self) -> &'static str {
        match self {
            Self::Administrador => "administrador",
            Self::Oficina => "oficina",
        }
    }
}

/// Información pública del usuario autenticado (sin hash de contraseña).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsuarioPublico {
    pub id: i64,
    pub usuario: String,
    pub nombre_mostrar: String,
    pub area: String,
    pub rol: RolUsuario,
    pub activo: bool,
    pub creado_en: String,
}

/// Credenciales para iniciar sesión con usuario y contraseña.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SolicitudLogin {
    pub usuario: String,
    pub contrasena: String,
}

/// Acceso rápido para equipos de oficina usando la clave compartida de empresa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SolicitudAccesoOficina {
    pub clave_oficina: String,
    pub nombre_mostrar: String,
    #[serde(default)]
    pub area: String,
}

/// Sesión emitida por la VPS tras autenticar al cliente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RespuestaSesion {
    pub token: String,
    pub expira_en: String,
    pub usuario: UsuarioPublico,
}

/// Datos para dar de alta una cuenta de oficina desde `Nexo.exe`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrearUsuarioOficinaDto {
    pub usuario: String,
    pub nombre_mostrar: String,
    #[serde(default)]
    pub area: String,
    pub contrasena: String,
}

/// Datos para activar, desactivar o actualizar datos de un usuario de oficina.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActualizarUsuarioOficinaDto {
    pub nombre_mostrar: Option<String>,
    pub area: Option<String>,
    pub activo: Option<bool>,
    pub nueva_contrasena: Option<String>,
}
