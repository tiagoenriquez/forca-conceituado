use rusqlite::{Error, OptionalExtension};

use crate::{
    config::database_config::conectar,
    models::palavra::{PalavraExibida, PalavraSalva},
};

pub fn atualizar(palavra: PalavraSalva, id: i64) -> Result<usize, Error> {
    conectar()?.execute(
        "UPDATE palavras SET nome = ?1, conceito = ?2 WHERE id = ?3",
        (&palavra.nome, &palavra.conceito, id),
    )
}

pub fn excluir(id: i64) -> Result<usize, Error> {
    conectar()?.execute("DELETE FROM palavras WHERE id = ?1", (id,))
}

pub fn inserir(palavra: PalavraSalva) -> Result<usize, Error> {
    conectar()?.execute(
        "INSERT INTO palavras (nome, conceito, assunto_id) VALUES (?1, ?2, ?3)",
        (&palavra.nome, &palavra.conceito, &palavra.assunto_id),
    )
}

pub fn listar(assunto_id: i64, trecho: String) -> Result<Vec<PalavraExibida>, Error> {
    let conexao = conectar()?;
    let mut stmt = conexao.prepare(
        "SELECT * FROM palavras WHERE assunto_id = ?1 AND nome LIKE '%' ||?2 ||'%' LIMIT 10",
    )?;
    let assuntos: Vec<PalavraExibida> = stmt
        .query_map((assunto_id, trecho), |row| {
            Ok(PalavraExibida {
                id: row.get(0)?,
                nome: row.get(1)?,
                conceito: row.get(2)?,
                assunto_id: row.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(assuntos)
}

pub fn procurar(id: i64) -> Result<Option<PalavraExibida>, Error> {
    let conexao = conectar()?;
    let mut stmt = conexao.prepare("SELECT * FROM palavras WHERE id = ?1")?;
    stmt.query_one([id], |row| {
        Ok(PalavraExibida {
            id: row.get(0)?,
            nome: row.get(1)?,
            conceito: row.get(2)?,
            assunto_id: row.get(3)?,
        })
    })
    .optional()
}

pub fn sortear(assunto_id: i64) -> Result<Option<PalavraExibida>, Error> {
    let conexao = conectar()?;
    let mut stmt = conexao
        .prepare("SELECT * FROM palavras WHERE assunto_id = ?1 ORDER BY RANDOM() LIMIT 1")?;
    stmt.query_one([assunto_id], |row| {
        Ok(PalavraExibida {
            id: row.get(0)?,
            nome: row.get(1)?,
            conceito: row.get(2)?,
            assunto_id: row.get(3)?,
        })
    })
    .optional()
}
