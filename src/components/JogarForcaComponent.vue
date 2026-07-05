<script setup lang="ts">
import { useForcaStore } from '../stores/forca'
import erro0 from '../assets/erros-0.png'
import erro1 from '../assets/erros-1.png'
import erro2 from '../assets/erros-2.png'
import erro3 from '../assets/erros-3.png'
import erro4 from '../assets/erros-4.png'
import erro5 from '../assets/erros-5.png'
import erro6 from '../assets/erros-6.png'
import { ref } from 'vue'

const imagens = [erro0, erro1, erro2, erro3, erro4, erro5, erro6]
const letra = ref('')
const store = useForcaStore()

function submeterLetra() {
  store.submeterLetra(letra.value.substring(0, 1))
  letra.value = ''
}
</script>

<template>
  <h1>Jogo da Forca</h1>
  <p><b>Conceito: </b>{{ store.palavra.conceito }}</p>
  <p><b>Palavra: </b>{{ store.jogo?.segredo.map((letra) => letra.toUpperCase()).join(' ') }}</p>
  <img v-if="store.jogo" :src="imagens[store.jogo.erros]" alt="" />
  <div class="row">
    <label for="letra">Letra</label>
    <input type="text" id="letra" v-model="letra" autofocus />
  </div>
  <p v-if="store.jogo?.letrasSubmetidas.length">
    <b>Letras submetidas: </b
    >{{
      store.jogo?.letrasSubmetidas
        .map((letra) => letra.toUpperCase())
        .sort((letra1, letra2) => letra1.localeCompare(letra2))
        .join(', ')
    }}
  </p>
  <button @click="submeterLetra">Submeter Letra</button>
</template>
