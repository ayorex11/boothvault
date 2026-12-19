<script setup>
defineProps({ title: String, subtitle: String, icon: { type: String, default: 'info' }, tone: { type: String, default: 'neutral' } })
defineEmits(['close'])
const tones = {
  neutral: 'bg-light-surface-container text-light-primary',
  danger: 'bg-status-cancelled-bg text-status-cancelled-text',
  warn: 'bg-status-disputed-bg text-status-disputed-text',
}
</script>

<template>
  <div role="dialog" aria-modal="true" class="fixed inset-0 z-50 bg-light-scrim/60 flex items-center justify-center p-5" @click.self="$emit('close')">
    <div class="bg-light-surface-container-lowest border border-light-outline-variant/70 rounded-lg max-w-lg w-full p-gutter-lg md:p-gutter-xl shadow-[0_16px_40px_-8px_rgba(0,17,42,0.20)] flex flex-col gap-gutter-lg">
      <div class="flex items-start justify-between gap-gutter-md">
        <div class="flex items-center gap-gutter-md">
          <div class="w-11 h-11 rounded-full flex items-center justify-center shrink-0" :class="tones[tone]">
            <span class="material-symbols-outlined text-title-lg" aria-hidden="true">{{ icon }}</span>
          </div>
          <div class="flex flex-col gap-0.5">
            <h2 class="font-headline text-title-lg text-light-primary">{{ title }}</h2>
            <p v-if="subtitle" class="font-body text-body-sm text-light-on-surface-variant">{{ subtitle }}</p>
          </div>
        </div>
        <button type="button" aria-label="Close dialog" class="w-9 h-9 rounded flex items-center justify-center text-light-on-surface-variant hover:bg-light-surface-container-low cursor-pointer" @click="$emit('close')">
          <span class="material-symbols-outlined text-title-lg" aria-hidden="true">close</span>
        </button>
      </div>
      <slot />
      <div class="flex flex-col-reverse sm:flex-row sm:items-center justify-end gap-gutter-sm">
        <slot name="actions" />
      </div>
    </div>
  </div>
</template>
