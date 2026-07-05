export interface Assunto {
  id?: number
  nome: string
}

export function criarAssunto(): Assunto {
  return { nome: '' }
}
