<script setup lang="ts">
import AdminMenuComponent from '../components/AdminMenuComponent.vue'
import EstatisticaComponent from '../components/EstatisticaComponent.vue'
import JogarForcaComponent from '../components/JogarForcaComponent.vue'
import MostrarPalavraCorretaComponent from '../components/MostrarPalavraCorretaComponent.vue'
import { useForcaStore } from '../stores/forca'

const store = useForcaStore()
</script>

<template>
  <AdminMenuComponent />
  <main>
    <JogarForcaComponent v-if="store.jogo?.status === 'em andamento'" />
    <MostrarPalavraCorretaComponent v-else />
    <EstatisticaComponent />
  </main>
</template>
