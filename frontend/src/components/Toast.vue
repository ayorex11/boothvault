<script setup>
import { ui, clearToast } from '../ui'
const tone = {
  info: 'bg-light-primary text-light-on-primary',
  success: 'bg-status-released-text text-white',
  error: 'bg-light-error text-light-on-error',
}
</script>

<template>
  <div v-if="ui.toast" role="status" class="fixed bottom-6 left-1/2 -translate-x-1/2 z-[60] max-w-[92vw] w-max">
    <div class="flex items-center gap-3 rounded-lg px-4 py-3 shadow-[0_8px_24px_-4px_rgba(0,17,42,0.25)] font-label text-label-lg" :class="tone[ui.toast.type]">
      <span>{{ ui.toast.text }}</span>
      <a v-if="ui.toast.link" :href="ui.toast.link" target="_blank" rel="noopener" class="underline whitespace-nowrap">View transaction</a>
      <button type="button" class="opacity-80 hover:opacity-100 cursor-pointer" aria-label="Dismiss" @click="clearToast">
        <span class="material-symbols-outlined text-title-md">close</span>
      </button>
    </div>
  </div>
</template>
