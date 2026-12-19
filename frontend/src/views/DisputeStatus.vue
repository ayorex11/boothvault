<script setup>
import { ref, computed, onMounted } from 'vue'
import { useRoute } from 'vue-router'
import AppHeader from '../components/AppHeader.vue'
import AppFooter from '../components/AppFooter.vue'
import StatusPill from '../components/StatusPill.vue'
import EvidenceGallery from '../components/EvidenceGallery.vue'
import { wallet } from '../wallet'
import { ADMIN_ADDRESS } from '../config'
import { ACCEPT, MAX_FILES, MAX_MB, checkFiles, uploadAll } from '../evidence'
import { notify } from '../ui'
import { api } from '../api'
import { loadBookingView } from '../events'
import { money, explainError } from '../chainutil'

const route = useRoute()
const id = Number(route.params.id)
const b = ref(null)
const dispute = ref(null)
const msg = ref('Loading dispute from Stellar...')
const evidence = ref([])
const adding = ref(false)

onMounted(async () => {
  try {
    ;[b.value, dispute.value, evidence.value] = await Promise.all([loadBookingView(id), api(`/disputes/${id}`).catch(() => null), api(`/disputes/${id}/evidence`).catch(() => [])])
  } catch (e) { msg.value = explainError(e) }
})

const open = computed(() => b.value?.status === 'Disputed')
const isParty = computed(() => !!wallet.address && !!b.value && [b.value.owner, b.value.event.organiser, ADMIN_ADDRESS].includes(wallet.address))
async function addFiles(ev) {
  const chosen = Array.from(ev.target.files)
  ev.target.value = ''
  const problem = checkFiles(chosen)
  if (problem) { notify(problem, { type: 'error' }); return }
  adding.value = true
  const failed = await uploadAll(id, chosen)
  adding.value = false
  if (failed.length) notify(failed.join('; '), { type: 'error' })
  else notify('Evidence added.', { type: 'success' })
  evidence.value = await api(`/disputes/${id}/evidence`).catch(() => evidence.value)
}
const outcome = computed(() => (b.value?.status === 'Released' ? 'organiser' : b.value?.status === 'Refunded' ? 'vendor' : null))
const steps = computed(() => [
  { label: 'Dispute raised', note: 'Funds locked in escrow', state: 'done' },
  { label: 'Admin review', note: 'An administrator reviews both sides', state: open.value ? 'active' : 'done' },
  { label: 'Resolved', note: outcome.value === 'vendor' ? 'Refunded to the vendor' : outcome.value === 'organiser' ? 'Paid to the organiser' : 'Waiting for a decision', state: outcome.value ? 'done' : 'idle' },
])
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
        <div class="flex flex-wrap items-center gap-gutter-sm">
          <h1 class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary">Dispute status</h1>
          <StatusPill :kind="open ? 'disputed' : outcome === 'vendor' ? 'refunded' : outcome === 'organiser' ? 'released' : 'held'" :label="open ? 'Under review' : outcome ? 'Resolved' : 'No dispute'" />
        </div>

        <section class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg flex flex-wrap items-center justify-between gap-gutter-md">
          <div class="flex flex-col gap-0.5">
            <span class="font-headline text-title-lg text-light-primary">{{ b.event.title }}</span>
            <span class="font-body text-body-sm text-light-on-surface-variant">Booking #{{ b.id }} · {{ b.event.dateShort }}</span>
          </div>
          <span class="font-headline text-title-lg tabular-nums">{{ money(b.amount) }}</span>
        </section>

        <p v-if="!open && !outcome" class="rounded-lg bg-light-surface-container-low p-gutter-md font-body text-body-md text-light-on-surface-variant">No dispute has been raised on this booking.</p>

        <section v-else class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg flex flex-col gap-gutter-lg">
          <ol class="flex flex-col gap-gutter-md">
            <li v-for="s in steps" :key="s.label" class="flex items-start gap-gutter-md">
              <span v-if="s.state === 'done'" class="w-6 h-6 mt-0.5 rounded-full bg-status-released-bg text-status-released-text flex items-center justify-center shrink-0"><span class="material-symbols-outlined text-body-md" aria-hidden="true">check</span></span>
              <span v-else-if="s.state === 'active'" class="w-6 h-6 mt-0.5 rounded-full bg-status-held-bg flex items-center justify-center shrink-0"><span class="w-2.5 h-2.5 rounded-full bg-status-held-text"></span></span>
              <span v-else class="w-6 h-6 mt-0.5 rounded-full bg-light-surface-container-high flex items-center justify-center shrink-0"><span class="w-1.5 h-1.5 rounded-full bg-light-outline"></span></span>
              <div class="flex flex-col"><span class="font-label text-label-lg" :class="s.state === 'idle' ? 'text-light-on-surface-variant' : 'text-light-primary'">{{ s.label }}</span><span class="font-body text-body-sm text-light-on-surface-variant">{{ s.note }}</span></div>
            </li>
          </ol>
          <div v-if="dispute" class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-1">
            <span class="font-label text-label-md text-light-on-surface-variant">Vendor's description</span>
            <p class="font-body text-body-md whitespace-pre-line">{{ dispute.reason }}</p>
          </div>
          <div class="flex flex-col gap-gutter-sm">
            <div class="flex items-center justify-between gap-gutter-md">
              <span class="font-label text-label-lg text-light-primary">Evidence ({{ evidence.length }})</span>
              <label v-if="open && isParty" class="px-3 py-1.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-md hover:bg-light-surface-container-low cursor-pointer">
                {{ adding ? 'Uploading...' : 'Add evidence' }}
                <input type="file" multiple :accept="ACCEPT" class="sr-only" :disabled="adding" @change="addFiles">
              </label>
            </div>
            <EvidenceGallery :items="evidence" :organiser="b.event.organiser" />
            <p v-if="!evidence.length" class="font-body text-body-sm text-light-on-surface-variant">No files have been attached yet. Up to {{ MAX_FILES }} files, {{ MAX_MB }} MB each.</p>
          </div>
          <div v-if="dispute && dispute.admin_note" class="rounded-md bg-status-held-bg/60 border border-status-held-text/20 p-gutter-md flex flex-col gap-1">
            <span class="font-label text-label-md text-status-held-text">Message from the administrator</span>
            <p class="font-body text-body-md text-status-held-text whitespace-pre-line">{{ dispute.admin_note }}</p>
          </div>
          <p v-if="open" class="font-body text-body-sm text-light-on-surface-variant">Your payment stays locked in the smart contract. Nobody can release it, including the organiser, until the administrator rules.</p>
          <p v-else-if="outcome" class="font-body text-body-md text-light-primary">The administrator ruled in favour of the {{ outcome }}.<template v-if="outcome === 'vendor'"> The vendor was refunded and received a share of the organiser's bond.</template> The decision is recorded on Stellar and cannot be changed.</p>
        </section>
      </template>
    </main>
    <AppFooter />
  </div>
</template>
