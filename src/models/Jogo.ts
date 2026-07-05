import { removerCaracteresEspeciaisDePalavra } from '../utils/PalavraManager'
import type { Palavra } from './Palavra'

export interface Jogo {
  acertos: number
  chances: number
  erros: number
  letrasSubmetidas: string[]
  palavra: Palavra
  segredo: string[]
  status: 'derrota' | 'em andamento' | 'vitória'
  tamanho: number
}

export function atualizarJogo(jogo: Jogo, letra: string): Jogo {
  const letraMinuscula = letra.toLowerCase()
  if (jogo.letrasSubmetidas.includes(letraMinuscula)) {
    return jogo
  }
  jogo.letrasSubmetidas.push(letraMinuscula)
  const palavraSemCaracteresEspeciais = removerCaracteresEspeciaisDePalavra(jogo.palavra.nome)
  if (palavraSemCaracteresEspeciais.includes(letraMinuscula)) {
    acertarLetra(palavraSemCaracteresEspeciais, letraMinuscula, jogo)
  } else {
    errarLetra(jogo)
  }
  return { ...jogo }
}

export function criarJogo(palavra: Palavra): Jogo {
  return {
    acertos: 0,
    chances: 6,
    erros: 0,
    letrasSubmetidas: [],
    palavra: { ...palavra, nome: palavra.nome.toLowerCase() },
    segredo: palavra.nome.split('').map((_) => '_'),
    status: 'em andamento',
    tamanho: palavra.nome.length,
  }
}

function acertarLetra(palavraSemCaracteresEspeciais: string, letraMinuscula: string, jogo: Jogo) {
  palavraSemCaracteresEspeciais.split('').forEach((letraDaPalavra, i) => {
    if (letraDaPalavra === letraMinuscula) {
      jogo.acertos++
      jogo.segredo[i] = letraDaPalavra
      if (jogo.acertos === jogo.tamanho) {
        jogo.status = 'vitória'
      }
    }
  })
}

function errarLetra(jogo: Jogo) {
  jogo.chances--
  jogo.erros++
  if (jogo.chances === 0) {
    jogo.status = 'derrota'
  }
}
