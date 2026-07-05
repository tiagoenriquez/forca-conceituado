<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'
import { useForcaStore } from '../stores/forca'
import { useRouter } from 'vue-router'
import { Palavra } from '../models/Palavra'

const router = useRouter()
const store = useForcaStore()

async function continuar() {
  await invoke<Palavra>('sortear_palavra', { assuntoId: store.assunto.id })
    .then((palavra) => store.adicionarJogo(palavra))
    .catch((erro) => {
      store.setErro(erro)
      router.push('/erro')
    })
}

function parar() {
  router.push('/')
}
</script>

<template>
  <h1 v-if="store.jogo?.status === 'vitória'">Parabéns! Você acertou!</h1>
  <h1 v-else>Que pena! Você errou.</h1>
  <h1>Palavra correta: {{ store.jogo?.palavra.nome }}</h1>
  <h1>Deseja jogar mais uma?</h1>
  <div class="row">
    <button @click="continuar">Sim</button>
    <button @click="parar">Não</button>
  </div>
</template>
