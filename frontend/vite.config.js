import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

// The browser calls /api/... and Vite forwards it to the Axum backend.
// This sidesteps CORS and Codespaces port-forwarding URLs.
const proxy = {
  '/api': { target: 'http://localhost:3000', changeOrigin: true, rewrite: (p) => p.replace(/^\/api/, '') },
}

export default defineConfig({
  plugins: [vue()],
  server: { host: true, port: 5173, proxy },
  preview: { host: true, port: 5173, proxy, allowedHosts: true },
  build: {
    rollupOptions: {
      output: { manualChunks: { stellar: ['@stellar/stellar-sdk'], vue: ['vue', 'vue-router'] } },
    },
  },
})
