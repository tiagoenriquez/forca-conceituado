use serde::{Deserialize, Serialize};
use std::{error::Error, fmt};
use tauri::http::StatusCode;

#[derive(Debug, Deserialize, Serialize)]
pub struct MyException {
    pub message: String,
    pub status: u16,
}

impl fmt::Display for MyException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (status: {})", self.message, self.status)
    }
}

impl Error for MyException {}

pub fn assunto_nao_encontrado_exception() -> MyException {
    recurso_nao_encontrado_exception("O assunto não foi encontrado".to_string())
}

pub fn map_db_exception<T>(result: Result<T, rusqlite::Error>) -> Result<T, MyException> {
    result.map_err(|err| unexpected_exception(err.to_string()))
}

pub fn palavra_nao_encontrada_exception() -> MyException {
    recurso_nao_encontrado_exception("A palavra não foi encontrad".to_string())
}

pub fn unexpected_exception(message: String) -> MyException {
    MyException {
        message,
        status: StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
    }
}

fn recurso_nao_encontrado_exception(message: String) -> MyException {
    MyException {
        message,
        status: StatusCode::NOT_FOUND.as_u16(),
    }
}
