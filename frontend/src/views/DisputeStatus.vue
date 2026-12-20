<script setup>
import { ref, computed, onMounted } from 'vue'
import { useRoute } from 'vue-router'
import AppHeader from '../components/AppHeader.vue'
import AppFooter from '../components/AppFooter.vue'
import StatusPill from '../components/StatusPill.vue'
import EvidenceGallery from '../components/EvidenceGallery.vue'
import { wallet } from '../wallet'
import * as chain from '../chain'
import { loadBookingView } from '../events'
import { loadDispute, postNote, when } from '../disputes'
import { ADMIN_ADDRESS } from '../config'
import { ACCEPT, MAX_FILES, MAX_MB, checkFiles, uploadAll, prettySize } from '../evidence'
import { act } from '../actions'
import { money, explainError } from '../chainutil'
import { notify } from '../ui'
import { useNow } from '../useNow'

const route = useRoute()
const id = Number(route.params.id)
const now = useNow(15000)
const b = ref(null)
const d = ref(null)
const msg = ref('Loading dispute from Stellar...')
const text = ref('')
const files = ref([])
const fileError = ref('')
const busy = ref(false)
const STALE_AFTER = 14 * 86400

async function load() {
  try {
    b.value = await loadBookingView(id)
    d.value = await loadDispute(b.value)
  } catch (e) { msg.value = explainError(e) }
}
onMounted(load)

const open = computed(() => b.value?.status === 'Disputed')
const outcome = computed(() => (b.value?.status === 'Released' ? 'organiser' : b.value?.status === 'Refunded' ? 'vendor' : null))
const role = computed(() => {
  if (!b.value || !wallet.address) return null
  if (wallet.address === b.value.owner) return 'vendor'
  if (wallet.address === b.value.event.organiser) return 'organiser'
  if (wallet.address === ADMIN_ADDRESS) return 'admin'
  return null
})
const canAdd = computed(() => open.value && (role.value === 'vendor' || role.value === 'organiser'))
const staleAt = computed(() => (b.value ? b.value.disputedAt + STALE_AFTER : 0))
const canClaimStale = computed(() => open.value && role.value === 'vendor' && now.value >= staleAt.value)
const request = computed(() => d.value?.request || null)
const requestOpen = computed(() => !!request.value && request.value.deadline > now.value)
const by = (who) => (d.value?.evidence || []).filter((f) => f.uploader === who)
const steps = computed(() => [
  { label: 'Dispute raised', note: 'Funds locked in escrow', state: 'done' },
  { label: 'Both sides respond', note: 'The organiser can answer and either side can add evidence', state: open.value ? 'active' : 'done' },
  { label: 'Administrator decides', note: outcome.value === 'vendor' ? 'Refunded to the vendor' : outcome.value === 'organiser' ? 'Paid to the organiser' : 'Waiting for a ruling', state: outcome.value ? 'done' : 'idle' },
])

function pick(ev) {
  const chosen = [...files.value, ...Array.from(ev.target.files)]
  ev.target.value = ''
  fileError.value = checkFiles(chosen)
  if (!fileError.value) files.value = chosen
}
const dropFile = (i) => { files.value = files.value.filter((_, j) => j !== i); fileError.value = '' }

async function submit() {
  const problem = checkFiles(files.value)
  if (problem) { notify(problem, { type: 'error' }); return }
  if (!text.value.trim() && !files.value.length) { notify('Write a message or attach a file first.', { type: 'error' }); return }
  busy.value = true
  try {
    if (text.value.trim()) await postNote(id, 'statement', text.value.trim())
    if (files.value.length) {
      const failed = await uploadAll(id, files.value)
      if (failed.length) throw new Error(failed.join('; '))
    }
    notify('Added to the dispute. Everyone involved can see it.', { type: 'success' })
    text.value = ''
    files.value = []
    await load()
  } catch (e) {
    notify(explainError(e), { type: 'error' })
  } finally {
    busy.value = false
  }
}

async function claimStale() {
  busy.value = true
  const r = await act(() => chain.claimStaleDispute(wallet.address, id), { kind: 'claim_stale_dispute', eventId: b.value.eventId, bookingId: id, ok: 'Your fee has been refunded.' })
  busy.value = false
  if (r) await load()
}
</script>

<template>
  <div class="min-h-screen flex flex-col bg-light-surface text-light-on-surface font-body">
    <AppHeader />
    <main class="flex-1 max-w-4xl w-full mx-auto px-5 md:px-page-x py-section-sm md:py-12 flex flex-col gap-gutter-lg">
      <router-link :to="role === 'organiser' ? '/organiser' : role === 'admin' ? '/admin' : '/bookings'" class="inline-flex items-center gap-1 font-label text-label-lg text-light-on-surface-variant hover:text-light-primary">
        <span class="material-symbols-outlined text-title-md" aria-hidden="true">arrow_back</span>Back
      </router-link>
      <p v-if="!b" class="py-12 text-center text-light-on-surface-variant">{{ msg }}</p>
      <template v-else>
        <div class="flex flex-wrap items-center gap-gutter-sm">
          <h1 class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary">Dispute</h1>
          <StatusPill :kind="open ? 'disputed' : outcome === 'vendor' ? 'refunded' : outcome === 'organiser' ? 'released' : 'held'" :label="open ? 'Under review' : outcome ? 'Resolved' : 'No dispute'" />
        </div>

        <section class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg flex flex-wrap items-center justify-between gap-gutter-md">
          <div class="flex flex-col gap-0.5">
            <span class="font-headline text-title-lg text-light-primary">{{ b.event.title }}</span>
            <span class="font-body text-body-sm text-light-on-surface-variant">Booking #{{ b.id }} · {{ b.event.dateShort }}</span>
          </div>
          <span class="font-headline text-title-lg tabular-nums">{{ money(b.amount) }}</span>
        </section>

        <p v-if="!open && !outcome" class="rounded-lg bg-light-surface-container-low p-gutter-md text-light-on-surface-variant">No dispute has been raised on this booking.</p>

        <template v-else>
          <div v-if="open && role === 'organiser'" class="rounded-lg bg-status-disputed-bg/60 border border-status-disputed-text/25 p-gutter-md font-body text-body-md text-status-disputed-text">
            A vendor disputed this booking. The payment stays locked until the administrator rules. This is your chance to give your side and add evidence below.
          </div>
          <div v-if="request" class="rounded-lg border p-gutter-md flex flex-col gap-1" :class="requestOpen ? 'bg-status-held-bg/60 border-status-held-text/25 text-status-held-text' : 'bg-light-surface-container-low border-light-outline-variant/60 text-light-on-surface-variant'">
            <span class="font-label text-label-lg">{{ requestOpen ? 'The administrator asked both sides for more evidence' : 'The administrator asked for more evidence (the deadline has passed)' }}</span>
            <p class="font-body text-body-md whitespace-pre-line">{{ request.body }}</p>
            <span class="font-body text-body-sm">Deadline: {{ when(request.deadline) }}. The funds stay locked until a decision is made.</span>
          </div>
          <div v-if="canClaimStale" class="rounded-lg bg-light-surface-container-lowest border border-light-outline-variant p-gutter-md flex flex-wrap items-center justify-between gap-gutter-md">
            <p class="font-body text-body-md text-light-primary max-w-xl">The administrator has not ruled in 14 days. You can now take your {{ money(b.amount) }} back. No bond share is paid because nobody judged the case.</p>
            <button type="button" class="px-gutter-md py-2 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary cursor-pointer disabled:opacity-50" :disabled="busy" @click="claimStale">{{ busy ? 'Waiting for wallet...' : 'Claim refund' }}</button>
          </div>
          <p v-else-if="open && role === 'vendor'" class="font-body text-body-sm text-light-on-surface-variant">If the administrator has not ruled by {{ when(staleAt) }}, you will be able to take your fee back.</p>

          <section class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg">
            <ol class="grid grid-cols-1 sm:grid-cols-3 gap-gutter-md">
              <li v-for="s in steps" :key="s.label" class="flex items-start gap-gutter-sm">
                <span v-if="s.state === 'done'" class="w-6 h-6 mt-0.5 rounded-full bg-status-released-bg text-status-released-text flex items-center justify-center shrink-0"><span class="material-symbols-outlined text-body-md" aria-hidden="true">check</span></span>
                <span v-else-if="s.state === 'active'" class="w-6 h-6 mt-0.5 rounded-full bg-status-held-bg flex items-center justify-center shrink-0"><span class="w-2.5 h-2.5 rounded-full bg-status-held-text"></span></span>
                <span v-else class="w-6 h-6 mt-0.5 rounded-full bg-light-surface-container-high flex items-center justify-center shrink-0"><span class="w-1.5 h-1.5 rounded-full bg-light-outline"></span></span>
                <div class="flex flex-col"><span class="font-label text-label-lg" :class="s.state === 'idle' ? 'text-light-on-surface-variant' : 'text-light-primary'">{{ s.label }}</span><span class="font-body text-body-sm text-light-on-surface-variant">{{ s.note }}</span></div>
              </li>
            </ol>
          </section>

          <div class="grid grid-cols-1 md:grid-cols-2 gap-gutter-lg items-start">
            <section class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg flex flex-col gap-gutter-md">
              <h2 class="font-headline text-title-md text-light-primary">Vendor's account</h2>
              <p v-if="d?.dispute" class="font-body text-body-md whitespace-pre-line">{{ d.dispute.reason }}</p>
              <p v-else class="font-body text-body-sm text-light-on-surface-variant">No written account was saved.</p>
              <div v-for="n in d?.vendorStatements || []" :key="n.id" class="rounded-md bg-light-surface-container-low p-gutter-md">
                <span class="font-label text-label-sm text-light-on-surface-variant">Follow-up · {{ when(n.created) }}</span>
                <p class="font-body text-body-md whitespace-pre-line">{{ n.body }}</p>
              </div>
              <EvidenceGallery :items="by(b.owner)" :organiser="b.event.organiser" />
            </section>

            <section class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg flex flex-col gap-gutter-md">
              <h2 class="font-headline text-title-md text-light-primary">Organiser's response</h2>
              <p v-if="!(d?.organiserStatements || []).length && !by(b.event.organiser).length" class="font-body text-body-sm text-light-on-surface-variant">The organiser has not responded yet.</p>
              <div v-for="n in d?.organiserStatements || []" :key="n.id" class="rounded-md bg-light-surface-container-low p-gutter-md">
                <span class="font-label text-label-sm text-light-on-surface-variant">{{ when(n.created) }}</span>
                <p class="font-body text-body-md whitespace-pre-line">{{ n.body }}</p>
              </div>
              <EvidenceGallery :items="by(b.event.organiser)" :organiser="b.event.organiser" />
            </section>
          </div>

          <section v-if="canAdd" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg flex flex-col gap-gutter-md">
            <h2 class="font-headline text-title-md text-light-primary">{{ role === 'organiser' ? 'Respond to this dispute' : 'Add more to your dispute' }}</h2>
            <textarea v-model="text" rows="4" :placeholder="role === 'organiser' ? 'Explain your side. The vendor and the administrator will see this.' : 'Add details or answer the organiser.'" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md focus:border-light-primary focus:ring-1 focus:ring-light-primary"></textarea>
            <label class="flex flex-col items-center justify-center gap-1 rounded-md border-2 border-dashed border-light-outline-variant px-gutter-md py-gutter-md text-center cursor-pointer hover:bg-light-surface-container-low">
              <span class="font-label text-label-lg text-light-primary">Attach photos, videos or a PDF</span>
              <span class="font-body text-body-sm text-light-on-surface-variant">Up to {{ MAX_FILES }} files at a time, {{ MAX_MB }} MB each.</span>
              <input type="file" multiple :accept="ACCEPT" class="sr-only" @change="pick">
            </label>
            <span v-if="fileError" class="font-body text-body-sm text-light-error">{{ fileError }}</span>
            <ul v-if="files.length" class="flex flex-col gap-1">
              <li v-for="(f, i) in files" :key="f.name + i" class="flex items-center justify-between gap-gutter-sm rounded bg-light-surface-container-low px-gutter-md py-1.5">
                <span class="font-body text-body-sm truncate">{{ f.name }} · {{ prettySize(f.size) }}</span>
                <button type="button" class="font-label text-label-md text-light-error cursor-pointer" @click="dropFile(i)">Remove</button>
              </li>
            </ul>
            <div class="flex justify-end"><button type="button" class="px-gutter-lg py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary cursor-pointer disabled:opacity-50" :disabled="busy" @click="submit">{{ busy ? 'Sending...' : 'Send' }}</button></div>
          </section>

          <section v-if="(d?.adminNotes || []).length" class="rounded-lg bg-status-held-bg/60 border border-status-held-text/20 p-gutter-md flex flex-col gap-gutter-sm">
            <span class="font-label text-label-md text-status-held-text">Messages from the administrator</span>
            <p v-for="n in d.adminNotes" :key="n.id" class="font-body text-body-md text-status-held-text whitespace-pre-line">{{ n.body }}</p>
          </section>

          <p v-if="outcome" class="font-body text-body-md text-light-primary">The administrator ruled in favour of the {{ outcome }}.<template v-if="outcome === 'vendor'"> The vendor was refunded and received a share of the organiser’s bond, capped at one booth fee.</template> The decision is recorded on Stellar and cannot be changed.</p>
          <p v-else class="font-body text-body-sm text-light-on-surface-variant">Your payment stays locked in the smart contract. Nobody can release it, including the organiser, until the administrator rules.</p>
        </template>
      </template>
    </main>
    <AppFooter />
  </div>
</template>
