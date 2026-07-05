use rusqlite::{Error, OptionalExtension};

use crate::{
    config::database_config::conectar,
    models::assunto::{AssuntoExibido, AssuntoSalvo},
};

pub fn atualizar(assunto: AssuntoSalvo, id: i64) -> Result<usize, Error> {
    conectar()?.execute(
        "UPDATE assuntos SET nome = ?1 WHERE id = ?2",
        (&assunto.nome, id),
    )
}

pub fn excluir(id: i64) -> Result<usize, Error> {
    conectar()?.execute("DELETE FROM assuntos WHERE id = ?1", (id,))
}

pub fn inserir(assunto: AssuntoSalvo) -> Result<usize, Error> {
    conectar()?.execute("INSERT INTO assuntos (nome) VALUES (?1)", (&assunto.nome,))
}

pub fn listar() -> Result<Vec<AssuntoExibido>, Error> {
    let conexao = conectar()?;
    let mut stmt = conexao.prepare("SELECT * FROM assuntos ORDER BY nome")?;
    let assuntos: Vec<AssuntoExibido> = stmt
        .query_map([], |row| {
            Ok(AssuntoExibido {
                id: row.get(0)?,
                nome: row.get(1)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(assuntos)
}

pub fn procurar(id: i64) -> Result<Option<AssuntoExibido>, Error> {
    let conexao = conectar()?;
    let mut stmt = conexao.prepare("SELECT * FROM assuntos WHERE id = ?1")?;
    stmt.query_one([id], |row| {
        Ok(AssuntoExibido {
            id: row.get(0)?,
            nome: row.get(1)?,
        })
    })
    .optional()
}
