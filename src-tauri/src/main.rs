// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use forca_conceituado_lib::config::database_config::criar_tabelas;

pub mod config;
pub mod exceptions;
pub mod migrations;
pub mod models;

fn main() {
    criar_tabelas();
    forca_conceituado_lib::run()
}
