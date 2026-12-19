<script setup>
defineProps({ label: String, icon: String, iconClass: { type: String, default: 'text-light-primary' }, value: String, sub: String })
</script>

<template>
  <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg shadow-[0_4px_16px_-4px_rgba(0,17,42,0.04)] flex flex-col gap-gutter-xs">
    <div class="flex items-center justify-between gap-gutter-sm">
      <span class="font-label text-label-md text-light-on-surface-variant">{{ label }}</span>
      <span class="material-symbols-outlined text-title-lg" :class="iconClass" aria-hidden="true">{{ icon }}</span>
    </div>
    <span class="font-headline text-headline-md text-light-primary tabular-nums">{{ value }}</span>
    <span class="font-body text-body-sm text-light-on-surface-variant">{{ sub }}</span>
  </div>
</template>
