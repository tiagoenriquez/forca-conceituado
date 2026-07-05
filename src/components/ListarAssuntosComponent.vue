<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'
import { criarAssunto, type Assunto } from '../models/Assunto'
import { useForcaStore } from '../stores/forca'
import { onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { Palavra } from '../models/Palavra'

const router = useRouter()
const store = useForcaStore()

function editar(assunto: Assunto) {
  store.setAssunto(assunto)
}

function gerenciarPalavras(assunto: Assunto) {
  store.setAssunto(assunto)
  router.push('/palavras')
}

async function sortearJogo(assunto: Assunto) {
  store.setAssunto(assunto)
  await invoke<Palavra>('sortear_palavra', { assuntoId: store.assunto.id })
    .then((palavra) => {
      store.adicionarJogo(palavra)
      router.push('/jogo')
    })
    .catch((erro) => {
      store.setErro(erro)
      router.push('/erro')
    })
}

async function excluir(id: number | undefined) {
  if (id) {
    await invoke('excluir_assunto', { id })
      .then((_) => {
        store.setAssunto(criarAssunto())
        listar()
      })
      .catch((erro) => {
      store.setErro(erro)
      router.push('/erro')
    })
  }
}

async function listar() {
  await invoke<Assunto[]>('listar_assuntos')
    .then((assuntos) => store.setAssuntos(assuntos))
    .catch((erro) => {
      store.setErro(erro)
      router.push('/erro')
    })
}

onMounted(() => listar())
</script>

<template>
  <h1 v-if="store.assuntos.length">Assuntos</h1>
  <table v-if="store.assuntos.length">
    <thead>
      <tr>
        <th>Nome</th>
        <th colspan="4"></th>
      </tr>
    </thead>
    <tbody>
      <tr v-for="assunto in store.assuntos" :key="assunto.id">
        <td>{{ assunto.nome }}</td>
        <td><button @click="() => sortearJogo(assunto)">Jogar</button></td>
        <td><button @click="() => editar(assunto)">Editar</button></td>
        <td><button @click="() => excluir(assunto.id)">Excluir</button></td>
        <td><button @click="() => gerenciarPalavras(assunto)">Palavras</button></td>
      </tr>
    </tbody>
  </table>
</template>
