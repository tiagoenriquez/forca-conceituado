use crate::{
    exceptions::my_exception::{assunto_nao_encontrado_exception, map_db_exception, MyException},
    models::assunto::{AssuntoExibido, AssuntoSalvo},
    repositories::assunto_repository,
};

pub fn atualizar(assunto: AssuntoSalvo, id: i64) -> Result<usize, MyException> {
    procurar(id)?;
    map_db_exception(assunto_repository::atualizar(assunto, id))
}

pub fn excluir(id: i64) -> Result<usize, MyException> {
    procurar(id)?;
    map_db_exception(assunto_repository::excluir(id))
}

pub fn inserir(assunto: AssuntoSalvo) -> Result<usize, MyException> {
    map_db_exception(assunto_repository::inserir(assunto))
}

pub fn listar() -> Result<Vec<AssuntoExibido>, MyException> {
    map_db_exception(assunto_repository::listar())
}

fn procurar(id: i64) -> Result<AssuntoExibido, MyException> {
    match map_db_exception(assunto_repository::procurar(id))? {
        Some(assunto) => Ok(assunto),
        None => Err(assunto_nao_encontrado_exception()),
    }
}
