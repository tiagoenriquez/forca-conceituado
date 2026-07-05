import { ref } from 'vue'
import { defineStore } from 'pinia'
import { criarAssunto, type Assunto } from '../models/Assunto'
import { criarPalavra, type Palavra } from '../models/Palavra'
import { atualizarJogo, criarJogo, type Jogo } from '../models/Jogo'

export const useForcaStore = defineStore('forca', () => {
  const assunto = ref<Assunto>(criarAssunto())
  const assuntos = ref<Assunto[]>([])
  const erro = ref('')
  const jogos = ref<Jogo[]>([])
  const jogo = ref<Jogo | undefined>(undefined)
  const palavra = ref<Palavra>(criarPalavra())
  const palavras = ref<Palavra[]>([])
  const trecho = ref('')

  function adicionarJogo(palavraSorteada: Palavra) {
    const novoJogo = criarJogo(palavraSorteada)
    jogos.value.push(novoJogo)
    jogo.value = novoJogo
    palavra.value = palavraSorteada
  }

  function setAssunto(value: Assunto) {
    assunto.value = value
    if (value.id) {
      palavra.value.assunto_id = value.id
    }
  }

  function setAssuntos(value: Assunto[]) {
    assuntos.value = value
  }

  function setErro(value: string) {
    erro.value = value
  }

  function setPalavra(value: Palavra) {
    palavra.value = value
    if (assunto.value.id) {
      palavra.value.assunto_id = assunto.value.id
    }
  }

  function setPalavras(value: Palavra[]) {
    palavras.value = value
  }

  function setTrecho(value: string) {
    trecho.value = value
  }

  function submeterLetra(letra: string) {
    if (jogo.value) {
      jogo.value = atualizarJogo(jogo.value, letra)
      jogos.value[jogos.value.length - 1] = jogo.value
    }
  }

  return {
    assunto,
    assuntos,
    erro,
    jogo,
    jogos,
    palavra,
    palavras,
    trecho,
    adicionarJogo,
    setAssunto,
    setAssuntos,
    setErro,
    setPalavra,
    setPalavras,
    setTrecho,
    submeterLetra,
  }
})
