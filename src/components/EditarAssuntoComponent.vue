<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'
import { useForcaStore } from '../stores/forca'
import { useRouter } from 'vue-router'

const router = useRouter()
const store = useForcaStore()

async function salvar() {
  const [method, parameters] = store.assunto.id
    ? ['atualizar_assunto', { assunto: store.assunto, id: store.assunto.id }]
    : ['inserir_assunto', { assunto: store.assunto }]
  await invoke(method, parameters)
    .then((_) => window.location.reload())
    .catch((erro) => {
      store.setErro(erro)
      router.push('/erro')
    })
}
</script>

<template>
  <h1>{{ store.assunto.id ? 'Edição' : 'Cadastro' }} de Assunto</h1>
  <div class="row">
    <label for="nome">Nome</label>
    <input type="text" id="nome" v-model="store.assunto.nome" autofocus />
  </div>
  <button @click="salvar">Salvar</button>
</template>
