//! Punto de entrada nativo Windows de `Nexo.exe`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    nexo_dev_lib::ejecutar();
}
