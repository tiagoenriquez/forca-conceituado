use crate::{
    exceptions::my_exception::{map_db_exception, palavra_nao_encontrada_exception, MyException},
    models::palavra::{PalavraExibida, PalavraSalva},
    repositories::palavra_repository,
};

pub fn atualizar(palavra: PalavraSalva, id: i64) -> Result<usize, MyException> {
    procurar(id)?;
    map_db_exception(palavra_repository::atualizar(palavra, id))
}

pub fn excluir(id: i64) -> Result<usize, MyException> {
    procurar(id)?;
    map_db_exception(palavra_repository::excluir(id))
}

pub fn inserir(palavra: PalavraSalva) -> Result<usize, MyException> {
    map_db_exception(palavra_repository::inserir(palavra))
}

pub fn listar(assunto_id: i64, trecho: String) -> Result<Vec<PalavraExibida>, MyException> {
    map_db_exception(palavra_repository::listar(assunto_id, trecho))
}

pub fn sortear(assunto_id: i64) -> Result<PalavraExibida, MyException> {
    match map_db_exception(palavra_repository::sortear(assunto_id))? {
        Some(palavra) => Ok(palavra),
        None => Err(palavra_nao_encontrada_exception()),
    }
}

fn procurar(id: i64) -> Result<PalavraExibida, MyException> {
    match map_db_exception(palavra_repository::procurar(id))? {
        Some(palavra) => Ok(palavra),
        None => Err(palavra_nao_encontrada_exception()),
    }
}
