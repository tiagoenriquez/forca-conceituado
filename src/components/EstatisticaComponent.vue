<script setup lang="ts">
import { useForcaStore } from '../stores/forca'

const store = useForcaStore()

function vitorias() {
  return store.jogos.reduce(
    (vitorias, jogo) => (jogo.status === 'vitória' ? vitorias + 1 : vitorias),
    0,
  )
}

function derrotas() {
  return store.jogos.reduce(
    (derrotas, jogo) => (jogo.status === 'derrota' ? derrotas + 1 : derrotas),
    0,
  )
}

function acertos() {
  return store.jogos.reduce((acertos, jogo) => acertos + jogo.acertos, 0)
}

function erros() {
  return store.jogos.reduce((erros, jogo) => erros + jogo.erros, 0)
}

function quantidadeDeJogos() {
  return store.jogos.filter((jogo) => jogo.status !== 'em andamento').length
}

function percentagemDeVitorias() {
  const fracao = quantidadeDeJogos() === 0 ? 0 : vitorias() / quantidadeDeJogos()
  return `${(fracao * 100).toFixed(2).replace('.', ',')} %`
}

function percentagemDeAcertos() {
  return `${((acertos() / (acertos() + erros())) * 100).toFixed(2).replace('.', ',')} %`
}
</script>

<template>
  <h1>Estatística</h1>
  <table>
    <tbody>
      <tr>
        <td>Vitórias</td>
        <td>{{ vitorias() }}</td>
      </tr>
      <tr>
        <td>Derrotas</td>
        <td>{{ derrotas() }}</td>
      </tr>
      <tr>
        <td>Acertos</td>
        <td>{{ acertos() }}</td>
      </tr>
      <tr>
        <td>Erros</td>
        <td>{{ erros() }}</td>
      </tr>
      <tr>
        <td>Porcentagem de vitórias</td>
        <td>{{ percentagemDeVitorias() }}</td>
      </tr>
      <tr>
        <td>Porcentagem de acertos</td>
        <td>{{ percentagemDeAcertos() }}</td>
      </tr>
    </tbody>
  </table>
</template>
