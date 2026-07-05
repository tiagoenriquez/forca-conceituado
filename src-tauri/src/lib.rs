// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

pub mod config;
pub mod controllers;
pub mod exceptions;
pub mod migrations;
pub mod models;
pub mod repositories;
pub mod services;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            controllers::assunto_controller::atualizar_assunto,
            controllers::assunto_controller::excluir_assunto,
            controllers::assunto_controller::inserir_assunto,
            controllers::assunto_controller::listar_assuntos,
            controllers::palavra_controller::atualizar_palavra,
            controllers::palavra_controller::excluir_palavra,
            controllers::palavra_controller::inserir_palavra,
            controllers::palavra_controller::listar_palavras,
            controllers::palavra_controller::sortear_palavra,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
