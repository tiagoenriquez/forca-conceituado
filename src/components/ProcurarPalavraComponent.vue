<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'
import { useForcaStore } from '../stores/forca'
import { useRouter } from 'vue-router'
import { Palavra } from '../models/Palavra'

const router = useRouter()
const store = useForcaStore()

async function listar() {
  await invoke<Palavra[]>(
    'listar_palavras',
    { assuntoId: store.assunto.id, trecho: store.trecho },
  )
    .then((palavras) => store.setPalavras(palavras))
    .catch((erro) => {
      store.setErro(erro)
      router.push('/erro')
    })
}
</script>

<template>
  <div class="column">
    <h1>Busca por Palavras</h1>
    <div class="row">
      <label for="trecho">Trecho</label>
      <input type="text" v-model="store.trecho" />
    </div>
    <button @click="listar">Procurar</button>
  </div>
</template>
