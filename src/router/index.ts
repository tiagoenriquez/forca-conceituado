import { createRouter, createWebHistory } from 'vue-router'
import AssuntoView from '../views/AssuntoView.vue'
import ErroView from '../views/ErroView.vue'
import PalavraView from '../views/PalavraView.vue'
import JogoView from '../views/JogoView.vue'

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [
    {
      path: '/',
      redirect: '/assuntos',
    },
    {
      path: '/assuntos',
      component: AssuntoView,
    },
    {
      path: '/erro',
      component: ErroView,
    },
    {
      path: '/jogo',
      component: JogoView,
    },
    {
      path: '/palavras',
      component: PalavraView,
    },
  ],
})

export default router
