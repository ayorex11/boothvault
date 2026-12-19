<script setup>
import { ref, computed, watch, onMounted } from 'vue'
import AppHeader from '../components/AppHeader.vue'
import AppFooter from '../components/AppFooter.vue'
import ModalShell from '../components/ModalShell.vue'
import EvidenceGallery from '../components/EvidenceGallery.vue'
import { wallet, connect } from '../wallet'
import * as chain from '../chain'
import { api } from '../api'
import { loadBookings } from '../events'
import { act } from '../actions'
import { money, explainError } from '../chainutil'
import { ADMIN_ADDRESS } from '../config'

const bookings = ref([])
const reasons = ref({})
const notes = ref({})
const evidence = ref({})
const loading = ref(false)
const loadError = ref('')
const busy = ref(false)
const deciding = ref(null) // { b, payOrganiser }
const isAdmin = computed(() => wallet.address === ADMIN_ADDRESS)
const short = (a) => `${a.slice(0, 4)}...${a.slice(-4)}`

async function load() {
  if (!isAdmin.value) return
  loading.value = true
  loadError.value = ''
  try {
    const [all, ds] = await Promise.all([loadBookings(), api('/disputes').catch(() => [])])
    bookings.value = all
    reasons.value = Object.fromEntries(ds.map((d) => [d.booking_id, d]))
    const open = all.filter((b) => b.status === 'Disputed')
    const lists = await Promise.all(open.map((b) => api(`/disputes/${b.id}/evidence`).catch(() => [])))
    evidence.value = Object.fromEntries(open.map((b, i) => [b.id, lists[i]]))
  } catch (e) { loadError.value = explainError(e) } finally { loading.value = false }
}
onMounted(load)
watch(() => wallet.address, load)

const queue = computed(() => bookings.value.filter((b) => b.status === 'Disputed').sort((a, b) => a.id - b.id))
const resolvedCount = computed(() => bookings.value.filter((b) => b.status !== 'Disputed' && reasons.value[b.id]).length)

async function decide() {
  const { b, payOrganiser } = deciding.value
  busy.value = true
  const note = (notes.value[b.id] || '').trim()
  if (note) await api(`/disputes/${b.id}/note`, { method: 'PUT', body: { note } }).catch((e) => console.error('[note]', e))
  const r = await act(() => chain.resolve(wallet.address, b.id, payOrganiser), { kind: 'resolve', eventId: b.eventId, bookingId: b.id, ok: payOrganiser ? 'Resolved: organiser paid.' : 'Resolved: vendor refunded.' })
  busy.value = false
  if (r) { deciding.value = null; await load() }
}
const btn1 = 'px-gutter-md py-2 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary cursor-pointer disabled:opacity-50'
const btn2 = 'px-gutter-md py-2 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low cursor-pointer'
</script>

<template>
  <div class="min-h-screen flex flex-col bg-light-surface text-light-on-surface font-body">
    <AppHeader />
    <main class="flex-1 max-w-5xl w-full mx-auto px-5 md:px-page-x py-section-sm md:py-12 flex flex-col gap-gutter-lg">
      <div class="flex flex-col gap-gutter-xs">
        <h1 class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary">Dispute resolution</h1>
        <p class="font-body text-body-md text-light-on-surface-variant max-w-prose">Decide each disputed booking. Your ruling moves the funds and is recorded on Stellar permanently.</p>
      </div>

      <div v-if="!wallet.address" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-xl text-center flex flex-col items-center gap-gutter-md">
        <h2 class="font-headline text-title-lg text-light-primary">Connect the administrator wallet</h2>
        <button type="button" :class="btn1" @click="connect">Connect wallet</button>
      </div>
      <div v-else-if="!isAdmin" class="rounded-lg bg-status-disputed-bg/60 border border-status-disputed-text/25 p-gutter-lg font-body text-body-md text-status-disputed-text">
        This area is only for the platform administrator. You are connected as {{ short(wallet.address) }}, and the administrator account is {{ short(ADMIN_ADDRESS) }}.
      </div>
      <p v-else-if="loading && !bookings.length" class="py-12 text-center text-light-on-surface-variant">Loading disputes from Stellar...</p>
      <div v-else-if="loadError" class="bg-light-error-container text-light-on-error-container rounded-lg p-gutter-lg">{{ loadError }}</div>

      <template v-else>
        <div class="flex items-center gap-gutter-md font-label text-label-lg text-light-on-surface-variant">
          <span>{{ queue.length }} open</span><span aria-hidden="true">·</span><span>{{ resolvedCount }} resolved</span>
        </div>
        <div v-if="!queue.length" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-xl text-center flex flex-col items-center gap-gutter-sm">
          <span class="material-symbols-outlined text-headline-lg text-status-released-text" aria-hidden="true">task_alt</span>
          <h2 class="font-headline text-title-lg text-light-primary">The queue is clear</h2>
          <p class="font-body text-body-md text-light-on-surface-variant">There are no open disputes.</p>
        </div>

        <article v-for="b in queue" :key="b.id" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col gap-gutter-md">
          <header class="flex flex-wrap items-start justify-between gap-gutter-md">
            <div class="flex flex-col gap-1">
              <h2 class="font-headline text-title-lg text-light-primary">{{ b.event.title }}</h2>
              <p class="font-body text-body-sm text-light-on-surface-variant">Booking #{{ b.id }} · {{ b.event.dateShort }}</p>
            </div>
            <span class="font-headline text-title-lg tabular-nums">{{ money(b.amount) }}</span>
          </header>
          <div class="grid grid-cols-1 sm:grid-cols-2 gap-gutter-md">
            <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-0.5">
              <span class="font-label text-label-md text-light-on-surface-variant">Vendor</span>
              <span class="font-mono text-mono-sm">{{ short(b.owner) }}</span>
            </div>
            <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-0.5">
              <span class="font-label text-label-md text-light-on-surface-variant">Organiser</span>
              <span class="font-mono text-mono-sm">{{ short(b.event.organiser) }}</span>
              <span class="inline-flex items-center gap-1 font-label text-label-sm" :class="b.event.tier.cls">{{ b.event.tier.label }} · {{ b.event.stats.completed }} completed · {{ b.event.stats.cancelled }} cancelled · {{ b.event.stats.lostDisputes }} disputes lost</span>
            </div>
          </div>
          <div class="rounded-md border border-light-outline-variant/60 p-gutter-md flex flex-col gap-1">
            <span class="font-label text-label-md text-light-on-surface-variant">Vendor's description</span>
            <p class="font-body text-body-md whitespace-pre-line">{{ reasons[b.id]?.reason || 'No written description was saved for this dispute.' }}</p>
          </div>
          <div v-if="(evidence[b.id] || []).length" class="flex flex-col gap-gutter-sm">
            <span class="font-label text-label-md text-light-on-surface-variant">Evidence ({{ evidence[b.id].length }})</span>
            <EvidenceGallery :items="evidence[b.id]" :organiser="b.event.organiser" />
          </div>
          <div class="flex flex-col gap-1.5">
            <label :for="'note-' + b.id" class="font-label text-label-lg text-light-primary">Message to the parties (optional)</label>
            <textarea :id="'note-' + b.id" v-model="notes[b.id]" rows="2" placeholder="Explain your decision. The vendor will see this." class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2 font-body text-body-md focus:border-light-primary focus:ring-1 focus:ring-light-primary"></textarea>
          </div>
          <footer class="flex flex-wrap justify-end gap-gutter-sm">
            <button type="button" :class="btn2" @click="deciding = { b, payOrganiser: true }">Pay organiser</button>
            <button type="button" :class="btn1" @click="deciding = { b, payOrganiser: false }">Refund vendor</button>
          </footer>
        </article>
      </template>
    </main>
    <AppFooter />

    <ModalShell v-if="deciding" :title="deciding.payOrganiser ? 'Pay the organiser?' : 'Refund the vendor?'" :subtitle="deciding.b.event.title" icon="gavel" tone="warn" @close="deciding = null">
      <div class="rounded-md bg-status-disputed-bg/60 border border-status-disputed-text/25 p-gutter-md">
        <p class="font-body text-body-md text-status-disputed-text">{{ money(deciding.b.amount) }} will be sent to the {{ deciding.payOrganiser ? 'organiser' : 'vendor' }}.<template v-if="!deciding.payOrganiser"> The vendor also receives {{ money(deciding.b.event.bondShare) }} from the organiser's bond, and it counts as a lost dispute on their record.</template> This decision is final and recorded on Stellar.</p>
      </div>
      <template #actions>
        <button type="button" :class="btn2" @click="deciding = null">Cancel</button>
        <button type="button" :class="btn1" :disabled="busy" @click="decide">{{ busy ? 'Waiting for wallet...' : 'Confirm ruling' }}</button>
      </template>
    </ModalShell>
  </div>
</template>
