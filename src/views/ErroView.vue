<script setup lang="ts">
import AdminMenuComponent from '../components/AdminMenuComponent.vue'
import { useForcaStore } from '../stores/forca'

const store = useForcaStore()
</script>

<template>
  <AdminMenuComponent />
  <main>
    <h1>Erro: {{ store.erro }}</h1>
  </main>
</template>
