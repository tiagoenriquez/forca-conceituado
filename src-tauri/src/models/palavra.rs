use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct PalavraExibida {
    pub id: i64,
    pub nome: String,
    pub conceito: String,
    pub assunto_id: i64,
}

#[derive(Deserialize, Serialize)]
pub struct PalavraSalva {
    pub nome: String,
    pub conceito: String,
    pub assunto_id: i64,
}
