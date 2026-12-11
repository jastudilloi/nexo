//! Script de compilación de Tauri v2 para `nexo-oficina`.

use std::fs;
use std::path::Path;

fn main() {
    let ruta_dist = Path::new("../../interfaz/dist-oficina");
    if !ruta_dist.exists() {
        let _ = fs::create_dir_all(ruta_dist);
    }
    let index = ruta_dist.join("index.html");
    if !index.exists() {
        let _ = fs::write(
            &index,
            "<!doctype html><html lang=\"es\"><body><div id=\"root\">Nexo Oficina cargando...</div></body></html>",
        );
    }

    tauri_build::build();
}
