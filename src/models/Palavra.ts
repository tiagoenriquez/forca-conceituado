export interface Palavra {
  id?: number
  nome: string
  conceito: string
  assunto_id: number
}

export function criarPalavra(): Palavra {
  return { id: 0, nome: '', conceito: '', assunto_id: 0 }
}
