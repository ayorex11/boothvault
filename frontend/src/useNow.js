import { ref, onMounted, onBeforeUnmount } from 'vue'

/** A "current time in seconds" ref that ticks, so time-based buttons enable themselves. */
export function useNow(everyMs = 5000) {
  const now = ref(Date.now() / 1000)
  let t
  onMounted(() => { t = setInterval(() => { now.value = Date.now() / 1000 }, everyMs) })
  onBeforeUnmount(() => clearInterval(t))
  return now
}
