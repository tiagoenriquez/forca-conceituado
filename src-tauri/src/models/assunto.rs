use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct AssuntoExibido {
    pub id: i64,
    pub nome: String,
}

#[derive(Deserialize, Serialize)]
pub struct AssuntoSalvo {
    pub nome: String,
}
