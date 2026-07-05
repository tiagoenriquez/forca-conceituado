use crate::{
    config::string_response_config::string_response,
    exceptions::my_exception::MyException,
    models::palavra::{PalavraExibida, PalavraSalva},
    services::palavra_service,
};

#[tauri::command]
pub fn atualizar_palavra(palavra: PalavraSalva, id: i64) -> Result<String, MyException> {
    string_response(
        palavra_service::atualizar(palavra, id),
        "A palavra foi atualizada com sucesso.".to_string(),
    )
}

#[tauri::command]
pub fn excluir_palavra(id: i64) -> Result<String, MyException> {
    string_response(
        palavra_service::excluir(id),
        "A palavra foi excluída com sucesso.".to_string(),
    )
}

#[tauri::command]
pub fn inserir_palavra(palavra: PalavraSalva) -> Result<String, MyException> {
    string_response(
        palavra_service::inserir(palavra),
        "A palavra foi cadastrada com sucesso.".to_string(),
    )
}

#[tauri::command]
pub fn listar_palavras(
    assunto_id: i64,
    trecho: String,
) -> Result<Vec<PalavraExibida>, MyException> {
    palavra_service::listar(assunto_id, trecho)
}

#[tauri::command]
pub fn sortear_palavra(assunto_id: i64) -> Result<PalavraExibida, MyException> {
    palavra_service::sortear(assunto_id)
}
