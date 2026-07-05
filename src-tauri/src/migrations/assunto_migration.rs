pub fn criar_tabela_de_assuntos() -> String {
    r#"
        CREATE TABLE IF NOT EXISTS assuntos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            nome VARCHAR (255)
        )
    "#
    .to_string()
}
