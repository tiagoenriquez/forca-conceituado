<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'
import { criarPalavra } from '../models/Palavra'
import { useForcaStore } from '../stores/forca'
import { useRouter } from 'vue-router'

const router = useRouter()
const store = useForcaStore()

async function salvar() {
  const [method, paramaters] = store.palavra.id
    ? ['atualizar_palavra', { palavra: store.palavra, id: store.palavra.id }]
    : ['inserir_palavra', { palavra: store.palavra }]
  await invoke(method, paramaters)
    .then((_) => {
      store.setPalavra(criarPalavra())
      store.setPalavras([])
      store.setTrecho(store.palavra.nome)
    }).catch((erro) => {
      store.setErro(erro)
      router.push('/erro')
    })
}
</script>

<template>
  <div class="column">
    <h1>{{ store.palavra.id ? 'Edição' : 'Cadastro' }} de Palavra</h1>
    <div class="row">
      <label for="nome">Nome</label>
      <input type="text" id="nome" v-model="store.palavra.nome" autofocus />
    </div>
    <div class="row">
      <label for="conceito">Conceito</label>
      <textarea id="conceito" cols="20" rows="8" v-model="store.palavra.conceito"></textarea>
    </div>
    <div class="row">
      <label for="assunto">Assunto</label>
      <input type="assunto" v-model="store.assunto.nome" readonly />
    </div>
    <button @click="salvar">Salvar</button>
  </div>
</template>
