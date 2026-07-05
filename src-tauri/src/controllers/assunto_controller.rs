use crate::{
    config::string_response_config::string_response,
    exceptions::my_exception::MyException,
    models::assunto::{AssuntoExibido, AssuntoSalvo},
    services::assunto_service,
};

#[tauri::command]
pub fn atualizar_assunto(assunto: AssuntoSalvo, id: i64) -> Result<String, MyException> {
    string_response(
        assunto_service::atualizar(assunto, id),
        "O assunto foi atualizado com sucesso.".to_string(),
    )
}

#[tauri::command]
pub fn excluir_assunto(id: i64) -> Result<String, MyException> {
    string_response(
        assunto_service::excluir(id),
        "O assunto foi excluído com sucesso.".to_string(),
    )
}

#[tauri::command]
pub fn inserir_assunto(assunto: AssuntoSalvo) -> Result<String, MyException> {
    string_response(
        assunto_service::inserir(assunto),
        "O assunto foi cadastrado com sucesso.".to_string(),
    )
}

#[tauri::command]
pub fn listar_assuntos() -> Result<Vec<AssuntoExibido>, MyException> {
    assunto_service::listar()
}
