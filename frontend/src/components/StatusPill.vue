<script setup>
const props = defineProps({ kind: { type: String, default: 'held' }, label: { type: String, default: '' } })
const map = {
  held: ['bg-status-held-bg text-status-held-text', 'bg-status-held-text', 'Held'],
  disputed: ['bg-status-disputed-bg text-status-disputed-text', 'bg-status-disputed-text', 'Disputed'],
  released: ['bg-status-released-bg text-status-released-text', 'bg-status-released-text', 'Released'],
  refunded: ['bg-status-refunded-bg text-status-refunded-text', 'bg-status-refunded-text', 'Refunded'],
  resale: ['bg-status-resale-bg text-status-resale-text', 'bg-status-resale-text', 'Listed for resale'],
  cancelled: ['bg-status-cancelled-bg text-status-cancelled-text', 'bg-status-cancelled-text', 'Cancelled'],
}
</script>

<template>
  <span role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full font-label text-label-md" :class="map[props.kind][0]">
    <span class="w-1.5 h-1.5 rounded-full" :class="map[props.kind][1]"></span>
    <span>{{ props.label || map[props.kind][2] }}</span>
  </span>
</template>
