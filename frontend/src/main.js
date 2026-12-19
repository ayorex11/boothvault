import { createApp } from 'vue'
import App from './App.vue'
import router from './router'
import { restoreSession } from './wallet'
import './style.css'

restoreSession()
createApp(App).use(router).mount('#app')
