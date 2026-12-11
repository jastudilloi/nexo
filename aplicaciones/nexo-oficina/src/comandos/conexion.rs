//! Comandos Tauri de configuración de servidor y sesión de oficina.

use crate::cliente_vps::{self, EstadoSesionOficina};
use crate::configuracion::{
    cargar_config_oficina, guardar_config_oficina, ruta_preconfig_junto_al_exe, ConfigOficina,
};
use crate::estado::EstadoOficina;
use nexo_compartido::errores::ResultadoDominio;
use tauri::State;

#[tauri::command]
pub async fn obtener_config_oficina(
    estado: State<'_, EstadoOficina>,
) -> ResultadoDominio<ConfigOficina> {
    let pre = ruta_preconfig_junto_al_exe();
    Ok(cargar_config_oficina(&estado.ruta_datos, pre.as_deref()))
}

#[tauri::command]
pub async fn guardar_url_vps_oficina(
    estado: State<'_, EstadoOficina>,
    url_servidor: String,
) -> ResultadoDominio<ConfigOficina> {
    let pre = ruta_preconfig_junto_al_exe();
    let mut cfg = cargar_config_oficina(&estado.ruta_datos, pre.as_deref());
    cfg.url_servidor = url_servidor;
    guardar_config_oficina(&estado.ruta_datos, &cfg)
}

#[tauri::command]
pub async fn probar_servidor_oficina(
    estado: State<'_, EstadoOficina>,
    url_servidor: String,
) -> ResultadoDominio<()> {
    cliente_vps::probar_salud_vps(&estado.http, &url_servidor).await
}

#[tauri::command]
pub async fn estado_sesion_oficina(
    estado: State<'_, EstadoOficina>,
) -> ResultadoDominio<EstadoSesionOficina> {
    Ok(cliente_vps::obtener_estado_sesion(&estado).await)
}

#[tauri::command]
pub async fn iniciar_sesion_cuenta_oficina(
    estado: State<'_, EstadoOficina>,
    url_servidor: String,
    usuario: String,
    contrasena: String,
) -> ResultadoDominio<EstadoSesionOficina> {
    cliente_vps::login_cuenta_oficina(&estado, &url_servidor, &usuario, &contrasena).await
}

#[tauri::command]
pub async fn iniciar_acceso_rapido_oficina(
    estado: State<'_, EstadoOficina>,
    url_servidor: String,
    clave_oficina: String,
    nombre_mostrar: String,
    area: String,
) -> ResultadoDominio<EstadoSesionOficina> {
    cliente_vps::acceso_rapido_oficina(
        &estado,
        &url_servidor,
        &clave_oficina,
        &nombre_mostrar,
        &area,
    )
    .await
}

#[tauri::command]
pub async fn cerrar_sesion_oficina(
    estado: State<'_, EstadoOficina>,
) -> ResultadoDominio<EstadoSesionOficina> {
    Ok(cliente_vps::cerrar_sesion(&estado).await)
}
