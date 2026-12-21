<script setup>
import { ref, watch, onBeforeUnmount } from 'vue'
import { fetchBlob } from '../api'
import { prettySize } from '../evidence'
import { ADMIN_ADDRESS } from '../config'

const props = defineProps({ items: { type: Array, default: () => [] }, organiser: { type: String, default: '' } })
const name = (n) => { try { return decodeURIComponent(n) } catch { return n } }
const who = (u, org) => (u === org ? 'Organiser' : u === ADMIN_ADDRESS ? 'Administrator' : 'Vendor')

// Evidence is private, so files are downloaded with the session and shown from a local copy.
const urls = ref({})
const failed = ref({})
async function load(list) {
  for (const e of list) {
    if (urls.value[e.id] || failed.value[e.id]) continue
    try {
      const blob = await fetchBlob(`/evidence/${e.id}/file`)
      urls.value = { ...urls.value, [e.id]: URL.createObjectURL(blob) }
    } catch {
      failed.value = { ...failed.value, [e.id]: true }
    }
  }
}
watch(() => props.items, (list) => load(list), { immediate: true, deep: true })
onBeforeUnmount(() => Object.values(urls.value).forEach((u) => URL.revokeObjectURL(u)))
</script>

<template>
  <div v-if="items.length" class="grid grid-cols-1 sm:grid-cols-2 gap-gutter-md">
    <figure v-for="e in items" :key="e.id" class="rounded-md border border-light-outline-variant/60 overflow-hidden bg-light-surface-container-lowest flex flex-col">
      <div v-if="!urls[e.id]" class="h-40 flex items-center justify-center bg-light-surface-container-low font-body text-body-sm text-light-on-surface-variant">{{ failed[e.id] ? 'Could not load this file' : 'Loading...' }}</div>
      <a v-else-if="e.mime.startsWith('image/')" :href="urls[e.id]" target="_blank" rel="noopener"><img :src="urls[e.id]" :alt="name(e.filename)" class="w-full h-40 object-cover"></a>
      <video v-else-if="e.mime.startsWith('video/')" :src="urls[e.id]" controls preload="metadata" class="w-full h-40 bg-black"></video>
      <a v-else :href="urls[e.id]" target="_blank" rel="noopener" class="h-40 flex flex-col items-center justify-center gap-1 bg-light-surface-container-low text-light-primary">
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
