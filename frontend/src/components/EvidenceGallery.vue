<script setup>
import { fileUrl, prettySize } from '../evidence'
import { ADMIN_ADDRESS } from '../config'
defineProps({ items: { type: Array, default: () => [] }, organiser: { type: String, default: '' } })
const name = (n) => { try { return decodeURIComponent(n) } catch { return n } }
const who = (u, org) => (u === org ? 'Organiser' : u === ADMIN_ADDRESS ? 'Administrator' : 'Vendor')
</script>

<template>
  <div v-if="items.length" class="grid grid-cols-1 sm:grid-cols-2 gap-gutter-md">
    <figure v-for="e in items" :key="e.id" class="rounded-md border border-light-outline-variant/60 overflow-hidden bg-light-surface-container-lowest flex flex-col">
      <a v-if="e.mime.startsWith('image/')" :href="fileUrl(e.id)" target="_blank" rel="noopener"><img :src="fileUrl(e.id)" :alt="name(e.filename)" class="w-full h-40 object-cover"></a>
      <video v-else-if="e.mime.startsWith('video/')" :src="fileUrl(e.id)" controls preload="metadata" class="w-full h-40 bg-black"></video>
      <a v-else :href="fileUrl(e.id)" target="_blank" rel="noopener" class="h-40 flex flex-col items-center justify-center gap-1 bg-light-surface-container-low text-light-primary">
        <span class="material-symbols-outlined text-headline-md" aria-hidden="true">description</span><span class="font-label text-label-md">Open PDF</span>
      </a>
      <figcaption class="p-gutter-sm flex flex-col gap-0.5">
        <span class="font-label text-label-md text-light-primary truncate">{{ name(e.filename) }}</span>
        <span class="font-body text-body-sm text-light-on-surface-variant">{{ who(e.uploader, organiser) }} · {{ prettySize(e.size) }}</span>
        <span class="font-mono text-mono-sm text-light-on-surface-variant" title="SHA-256 fingerprint of the file">sha256 {{ e.sha256.slice(0, 12) }}...</span>
      </figcaption>
    </figure>
  </div>
</template>
