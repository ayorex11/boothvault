<script setup>
import { ref, computed, onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import AppHeader from '../components/AppHeader.vue'
import AppFooter from '../components/AppFooter.vue'
import { wallet, connect } from '../wallet'
import * as chain from '../chain'
import { api } from '../api'
import { loadBookingView } from '../events'
import { act } from '../actions'
import { money, explainError } from '../chainutil'
import { ACCEPT, MAX_FILES, MAX_MB, checkFiles, uploadAll, prettySize } from '../evidence'
import { notify } from '../ui'
import { useNow } from '../useNow'

const route = useRoute()
const router = useRouter()
const id = Number(route.params.id)
const now = useNow(1000)
const b = ref(null)
const msg = ref('Loading booking from Stellar...')
const reason = ref('')
const busy = ref(false)
const files = ref([])
const fileError = ref('')
const chips = ['Booth was not as described', 'Power or utilities missing', 'Event did not run as promised', 'Low footfall compared with the promise']

onMounted(async () => {
  try { b.value = await loadBookingView(id) } catch (e) { msg.value = explainError(e) }
})

const windowEnd = computed(() => (b.value ? b.value.event.completedAt + b.value.event.windowSecs : 0))
const left = computed(() => Math.max(0, Math.floor(windowEnd.value - now.value)))
const countdown = computed(() => {
  const s = left.value
  const h = Math.floor(s / 3600), m = Math.floor((s % 3600) / 60), sec = s % 60
  return h ? `${h}h ${m}m left` : m ? `${m}m ${sec}s left` : `${sec}s left`
})
const problem = computed(() => {
  if (!b.value) return ''
  if (wallet.address && b.value.owner !== wallet.address) return 'Only the current owner of this booking can dispute it.'
  if (b.value.status !== 'Held') return 'This booking can no longer be disputed.'
  if (!b.value.event.completed) return 'The organiser has not confirmed the event yet, so there is nothing to dispute.'
  if (left.value <= 0) return 'The dispute window has closed.'
  return ''
})
const ready = computed(() => !problem.value && reason.value.trim().length >= 10)

function pick(ev) {
  const chosen = [...files.value, ...Array.from(ev.target.files)]
  fileError.value = checkFiles(chosen)
  if (!fileError.value) files.value = chosen
  ev.target.value = ''
}
const dropFile = (i) => { files.value = files.value.filter((_, j) => j !== i); fileError.value = '' }

async function submit() {
  if (!wallet.address) { await connect(); if (!wallet.address) return }
  busy.value = true
  const r = await act(() => chain.raiseDispute(wallet.address, id), { kind: 'raise_dispute', eventId: b.value.eventId, bookingId: id, ok: 'Dispute raised. Your funds stay locked.' })
  if (r) {
    await api('/disputes', { method: 'POST', body: { booking_id: id, event_id: b.value.eventId, reason: reason.value.trim() } }).catch((e) => console.error('[dispute text]', e))
    if (files.value.length) {
      notify('Uploading your evidence...', { sticky: true })
      const failed = await uploadAll(id, files.value)
      if (failed.length) notify('Dispute raised, but some files failed to upload: ' + failed.join('; '), { type: 'error', sticky: true })
      else notify('Dispute raised and evidence uploaded.', { type: 'success' })
    }
    router.push(`/bookings/${id}/dispute/status`)
  }
  busy.value = false
}
</script>

<template>
  <div class="min-h-screen flex flex-col bg-light-surface text-light-on-surface font-body">
    <AppHeader />
    <main class="flex-1 max-w-3xl w-full mx-auto px-5 md:px-page-x py-section-sm md:py-12 flex flex-col gap-gutter-lg">
      <router-link to="/bookings" class="inline-flex items-center gap-1 font-label text-label-lg text-light-on-surface-variant hover:text-light-primary">
        <span class="material-symbols-outlined text-title-md" aria-hidden="true">arrow_back</span>Back to my bookings
      </router-link>
      <p v-if="!b" class="py-12 text-center text-light-on-surface-variant">{{ msg }}</p>
      <template v-else>
        <div class="flex flex-col gap-gutter-xs">
          <h1 class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary">Raise a dispute</h1>
          <p class="font-body text-body-md text-light-on-surface-variant">Tell us what went wrong. Your payment stays locked until an administrator decides.</p>
        </div>

        <section class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg flex flex-wrap items-center justify-between gap-gutter-md">
          <div class="flex flex-col gap-0.5">
            <span class="font-headline text-title-lg text-light-primary">{{ b.event.title }}</span>
            <span class="font-body text-body-sm text-light-on-surface-variant">Booking #{{ b.id }} · {{ b.event.dateShort }}</span>
          </div>
          <div class="flex flex-col items-end gap-0.5">
            <span class="font-headline text-title-lg tabular-nums">{{ money(b.amount) }}</span>
            <span v-if="!problem" class="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full bg-status-disputed-bg text-status-disputed-text font-label text-label-md tabular-nums">
              <span class="material-symbols-outlined text-body-md" aria-hidden="true">timer</span>{{ countdown }}
            </span>
          </div>
        </section>

        <div v-if="problem" class="rounded-lg bg-status-disputed-bg/60 border border-status-disputed-text/25 p-gutter-md font-body text-body-md text-status-disputed-text">{{ problem }}</div>

        <section class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg flex flex-col gap-gutter-md">
          <div class="flex flex-wrap gap-gutter-sm">
            <button v-for="c in chips" :key="c" type="button" class="px-3 py-1.5 rounded-full bg-light-surface-container-low border border-light-outline-variant/70 font-label text-label-md text-light-primary hover:bg-light-surface-container cursor-pointer" @click="reason = reason ? reason + ' ' + c + '.' : c + '.'">{{ c }}</button>
          </div>
          <div class="flex flex-col gap-1.5">
            <label for="reason" class="font-label text-label-lg text-light-primary">Describe the problem</label>
            <textarea id="reason" v-model="reason" rows="5" placeholder="What happened? Be specific, the administrator reads this before deciding." class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md focus:border-light-primary focus:ring-1 focus:ring-light-primary"></textarea>
            <span class="font-body text-body-sm text-light-on-surface-variant">At least 10 characters.</span>
          </div>
          <div class="flex flex-col gap-1.5">
            <span class="font-label text-label-lg text-light-primary">Evidence (optional)</span>
            <label class="flex flex-col items-center justify-center gap-1 rounded-md border-2 border-dashed border-light-outline-variant px-gutter-md py-gutter-lg text-center cursor-pointer hover:bg-light-surface-container-low">
              <span class="material-symbols-outlined text-title-lg text-light-on-surface-variant" aria-hidden="true">upload_file</span>
              <span class="font-label text-label-lg text-light-primary">Add photos, videos or a PDF</span>
              <span class="font-body text-body-sm text-light-on-surface-variant">Up to {{ MAX_FILES }} files, {{ MAX_MB }} MB each. Each file gets a fingerprint so it cannot be swapped later.</span>
              <input type="file" multiple :accept="ACCEPT" class="sr-only" @change="pick">
            </label>
            <span v-if="fileError" class="font-body text-body-sm text-light-error">{{ fileError }}</span>
            <ul v-if="files.length" class="flex flex-col gap-1">
              <li v-for="(f, i) in files" :key="f.name + i" class="flex items-center justify-between gap-gutter-sm rounded bg-light-surface-container-low px-gutter-md py-1.5">
                <span class="font-body text-body-sm truncate">{{ f.name }} · {{ prettySize(f.size) }}</span>
                <button type="button" class="font-label text-label-md text-light-error cursor-pointer" @click="dropFile(i)">Remove</button>
              </li>
            </ul>
          </div>
          <div class="flex justify-end">
            <button type="button" class="px-gutter-lg py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary cursor-pointer disabled:opacity-50" :disabled="busy || !ready" @click="submit">{{ busy ? 'Waiting for wallet...' : 'Raise dispute' }}</button>
          </div>
        </section>
      </template>
    </main>
    <AppFooter />
  </div>
</template>
