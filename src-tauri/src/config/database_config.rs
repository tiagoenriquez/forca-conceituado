use std::path::PathBuf;

use rusqlite::{Connection, Error};

use crate::migrations::{
    assunto_migration::criar_tabela_de_assuntos, palavra_migration::criar_tabela_de_palavras,
};

pub fn conectar() -> Result<Connection, Error> {
    let mut path = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push("forca_conceituado");
    if cfg!(debug_assertions) {
        path.push("dev");
    }
    std::fs::create_dir_all(&path).expect("Houve erro ao criar diretório para banco de dados.");
    path.push(".forca-conceituado.sqlite3");
    Connection::open(path.to_string_lossy().to_string())
}

pub fn criar_tabelas() {
    match conectar() {
        Ok(connection) => {
            criar_tabela(
                &connection,
                criar_tabela_de_assuntos(),
                "assuntos".to_string(),
            );
            criar_tabela(
                &connection,
                criar_tabela_de_palavras(),
                "palavras".to_string(),
            )
        }
        Err(_) => print!("Houve erro na conexão com banco de dados."),
    }
}

fn criar_tabela(connection: &Connection, migracao: String, tabela: String) {
    match connection.execute(migracao.as_str(), ()) {
        Ok(_) => print!("A tabela de {} foi criada com sucesso", tabela),
        Err(_) => print!("Houve erro na criação da tabela de {}.", tabela),
    }
}
