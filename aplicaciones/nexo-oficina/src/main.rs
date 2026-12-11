//! Punto de entrada nativo Windows de `Nexo Oficina.exe`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    nexo_oficina_lib::ejecutar();
}
