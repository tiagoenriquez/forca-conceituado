<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'
import type { Palavra } from '../models/Palavra'
import { useForcaStore } from '../stores/forca'
import { useRouter } from 'vue-router'

const router = useRouter()
const store = useForcaStore()

function editar(palavra: Palavra) {
  store.setPalavra(palavra)
}

function pesquisar() {
  store.setPalavras([])
}

async function excluir(id: number | undefined) {
  if (id) {
    await invoke('excluir_palavra', { id })
      .then((_) => window.location.reload())
      .catch((erro) => {
      store.setErro(erro)
      router.push('/erro')
    })
  }
}
</script>

<template>
  <div class="column">
    <h1>Palavras sobre {{ store.assunto.nome }} com trecho "{{ store.trecho }}"</h1>
    <table>
      <thead>
        <tr>
          <th>Palavra</th>
          <th>Conceito</th>
          <th colspan="2"></th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="palavra in store.palavras" :key="palavra.id">
          <td>{{ palavra.nome }}</td>
          <td>
            {{ palavra.conceito.substring(0, 50) }}
            {{ palavra.conceito.length > 50 ? ' [...]' : '' }}
          </td>
          <td><button @click="() => editar(palavra)">Editar</button></td>
          <td><button @click="excluir(palavra.id)">Excluir</button></td>
        </tr>
      </tbody>
    </table>
    <button @click="pesquisar">Pesquisar outro trecho</button>
  </div>
</template>
