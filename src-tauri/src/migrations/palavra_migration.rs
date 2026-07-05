pub fn criar_tabela_de_palavras() -> String {
    r#"
        CREATE TABLE IF NOT EXISTS palavras (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            nome VARCHAR (255),
            conceito TEXT,
            assunto_id INEGER,
            FOREIGN KEY (assunto_id) REFERENCES assuntos (id)
        )
    "#
    .to_string()
}
