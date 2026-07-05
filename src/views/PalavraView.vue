<script setup lang="ts">
import AdminMenuComponent from '../components/AdminMenuComponent.vue'
import EditarPalavraComponent from '../components/EditarPalavraComponent.vue'
import ListarPalavrasComponent from '../components/ListarPalavrasComponent.vue'
import ProcurarPalavraComponent from '../components/ProcurarPalavraComponent.vue'
import { useForcaStore } from '../stores/forca'

const store = useForcaStore()
</script>

<template>
  <AdminMenuComponent />
  <main>
    <div class="row">
      <EditarPalavraComponent />
      <ProcurarPalavraComponent v-if="!store.palavras.length" />
      <ListarPalavrasComponent v-else />
    </div>
  </main>
</template>
