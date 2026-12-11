//! Pruebas unitarias de configuración predefinida y validación de capturas base64 en `nexo-oficina`.

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use nexo_oficina_lib::cliente_vps::{decodificar_captura_base64, CapturaSubidaDto};
use nexo_oficina_lib::configuracion::{
    cargar_config_oficina, guardar_config_oficina, ConfigOficina,
};
use std::fs;
use tempfile::TempDir;

#[test]
fn carga_preconfig_y_persiste_configuracion_oficina() {
    let dir_datos = TempDir::new().unwrap();
    let dir_exe = TempDir::new().unwrap();
    let ruta_pre = dir_exe.path().join("config-oficina.json");

    fs::write(
        &ruta_pre,
        r#"{"url_servidor":"https://nexo.empresa.com/","ultimo_usuario":"soporte","ultimo_nombre":"Ana","ultima_area":"Caja"}"#,
    )
    .unwrap();

    // Sin config previa, toma la preconfiguración junto al ejecutable
    let cargada = cargar_config_oficina(dir_datos.path(), Some(&ruta_pre));
    assert_eq!(cargada.url_servidor, "https://nexo.empresa.com");
    assert_eq!(cargada.ultimo_nombre, "Ana");

    // Al guardar nueva URL en %APPDATA%, prevalece sobre la preconfiguración
    guardar_config_oficina(
        dir_datos.path(),
        &ConfigOficina {
            url_servidor: "https://vps2.empresa.com/".into(),
            ultimo_usuario: "laura".into(),
            ultimo_nombre: "Laura".into(),
            ultima_area: "Ventas".into(),
        },
    )
    .unwrap();

    let personalizada = cargar_config_oficina(dir_datos.path(), Some(&ruta_pre));
    assert_eq!(personalizada.url_servidor, "https://vps2.empresa.com");
    assert_eq!(personalizada.ultimo_usuario, "laura");
}

#[test]
fn decodifica_captura_data_url_y_rechaza_entradas_invalidas() {
    let png_bytes: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    let valido = CapturaSubidaDto {
        nombre: "error.png".into(),
        tipo_mime: "image/png".into(),
        datos_base64: format!("data:image/png;base64,{}", BASE64.encode(png_bytes)),
    };
    let decodificado = decodificar_captura_base64(&valido).unwrap();
    assert_eq!(decodificado, png_bytes);

    let vacio = CapturaSubidaDto {
        nombre: "vacio.png".into(),
        tipo_mime: "image/png".into(),
        datos_base64: "   ".into(),
    };
    assert!(decodificar_captura_base64(&vacio).is_err());

    let corrupto = CapturaSubidaDto {
        nombre: "roto.png".into(),
        tipo_mime: "image/png".into(),
        datos_base64: "data:image/png;base64,%%%invalido%%%".into(),
    };
    assert!(decodificar_captura_base64(&corrupto).is_err());
}
