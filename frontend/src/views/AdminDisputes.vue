<script setup>
import { ref, computed, watch, onMounted } from 'vue'
import AppHeader from '../components/AppHeader.vue'
import AppFooter from '../components/AppFooter.vue'
import ModalShell from '../components/ModalShell.vue'
import EvidenceGallery from '../components/EvidenceGallery.vue'
import { wallet, connect } from '../wallet'
import * as chain from '../chain'
import { loadBookings } from '../events'
import { loadDispute, postNote, when } from '../disputes'
import { act } from '../actions'
import { money, explainError } from '../chainutil'
import { notify } from '../ui'
import { ADMIN_ADDRESS } from '../config'
import { useNow } from '../useNow'

const now = useNow(30000)
const bookings = ref([])
const info = ref({})
const notes = ref({})
const loading = ref(false)
const loadError = ref('')
const busy = ref(false)
const deciding = ref(null) // { b, payOrganiser }
const asking = ref(null) // { b, message, hours }
const isAdmin = computed(() => wallet.address === ADMIN_ADDRESS)
const short = (a) => `${a.slice(0, 4)}...${a.slice(-4)}`
const STALE_AFTER = 30 * 86400

async function load() {
  if (!isAdmin.value) return
  loading.value = true
  loadError.value = ''
  try {
    bookings.value = await loadBookings()
    const open = bookings.value.filter((b) => b.status === 'Disputed')
    const all = await Promise.all(open.map((b) => loadDispute(b)))
    info.value = Object.fromEntries(open.map((b, i) => [b.id, all[i]]))
  } catch (e) { loadError.value = explainError(e) } finally { loading.value = false }
}
onMounted(load)
watch(() => wallet.address, load)

const queue = computed(() => bookings.value.filter((b) => b.status === 'Disputed').sort((a, b) => a.disputedAt - b.disputedAt))
const requestOpen = (id) => { const r = info.value[id]?.request; return !!r && r.deadline > now.value }
const byParty = (id, who) => (info.value[id]?.evidence || []).filter((f) => f.uploader === who)

async function decide() {
  const { b, payOrganiser } = deciding.value
  busy.value = true
  const note = (notes.value[b.id] || '').trim()
  if (note) await postNote(b.id, 'admin_note', note).catch((e) => console.error('[note]', e))
  const r = await act(() => chain.resolve(wallet.address, b.id, payOrganiser), { kind: 'resolve', eventId: b.eventId, bookingId: b.id, ok: payOrganiser ? 'Resolved: organiser paid.' : 'Resolved: vendor refunded.' })
  busy.value = false
  if (r) { deciding.value = null; await load() }
}

// Deadlines must end at least 2 days before the automatic-refund date, so the evidence round can finish first.
const hoursLeft = (b) => Math.floor((b.disputedAt + STALE_AFTER - 2 * 86400 - now.value) / 3600)
const choices = computed(() => (asking.value ? [24, 48, 72, 168].filter((h) => h <= hoursLeft(asking.value.b)) : []))
function openAsk(b) {
  const c = [24, 48, 72, 168].filter((h) => h <= hoursLeft(b))
  asking.value = { b, message: '', hours: c.includes(48) ? 48 : c[0] || 0 }
}

async function askMore() {
  const { b, message, hours } = asking.value
  if (!message.trim()) { notify('Tell both sides what you need to see.', { type: 'error' }); return }
  busy.value = true
  try {
    await postNote(b.id, 'evidence_request', message.trim(), Math.floor(Date.now() / 1000) + Number(hours) * 3600)
    notify('Both sides can now see your request. The funds stay locked.', { type: 'success' })
    asking.value = null
    await load()
  } catch (e) { notify(explainError(e), { type: 'error' }) } finally { busy.value = false }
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
        <p class="font-body text-body-md text-light-on-surface-variant max-w-prose">Hear both sides, ask for more evidence if it is not conclusive, then decide. Your ruling moves the funds and is recorded on Stellar permanently.</p>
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
        <div class="font-label text-label-lg text-light-on-surface-variant">{{ queue.length }} open</div>
        <div v-if="!queue.length" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-xl text-center flex flex-col items-center gap-gutter-sm">
          <span class="material-symbols-outlined text-headline-lg text-status-released-text" aria-hidden="true">task_alt</span>
          <h2 class="font-headline text-title-lg text-light-primary">The queue is clear</h2>
          <p class="font-body text-body-md text-light-on-surface-variant">There are no open disputes.</p>
        </div>

        <article v-for="b in queue" :key="b.id" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col gap-gutter-md">
          <header class="flex flex-wrap items-start justify-between gap-gutter-md">
            <div class="flex flex-col gap-1">
              <h2 class="font-headline text-title-lg text-light-primary">{{ b.event.title }}</h2>
              <p class="font-body text-body-sm text-light-on-surface-variant">Booking #{{ b.id }} · {{ b.event.dateShort }} · disputed {{ when(b.disputedAt) }}</p>
              <p class="font-body text-body-sm text-light-on-surface-variant">If nobody rules by {{ when(b.disputedAt + STALE_AFTER) }}, the vendor can reclaim the fee automatically.</p>
            </div>
            <div class="flex flex-col items-end gap-1">
              <span class="font-headline text-title-lg tabular-nums">{{ money(b.amount) }}</span>
              <span v-if="requestOpen(b.id)" class="px-2.5 py-0.5 rounded-full bg-status-held-bg text-status-held-text font-label text-label-sm">More evidence requested until {{ when(info[b.id].request.deadline) }}</span>
            </div>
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

          <div class="grid grid-cols-1 md:grid-cols-2 gap-gutter-md items-start">
            <div class="rounded-md border border-light-outline-variant/60 p-gutter-md flex flex-col gap-gutter-sm">
              <span class="font-label text-label-md text-light-on-surface-variant">Vendor's account</span>
              <p class="font-body text-body-md whitespace-pre-line">{{ info[b.id]?.dispute?.reason || 'No written description was saved.' }}</p>
              <p v-for="n in info[b.id]?.vendorStatements || []" :key="n.id" class="font-body text-body-sm whitespace-pre-line rounded bg-light-surface-container-low p-gutter-sm">{{ n.body }}</p>
              <EvidenceGallery :items="byParty(b.id, b.owner)" :organiser="b.event.organiser" />
            </div>
            <div class="rounded-md border border-light-outline-variant/60 p-gutter-md flex flex-col gap-gutter-sm">
              <span class="font-label text-label-md text-light-on-surface-variant">Organiser's response</span>
              <p v-if="!(info[b.id]?.organiserStatements || []).length && !byParty(b.id, b.event.organiser).length" class="font-body text-body-sm text-light-on-surface-variant">The organiser has not responded yet.</p>
              <p v-for="n in info[b.id]?.organiserStatements || []" :key="n.id" class="font-body text-body-md whitespace-pre-line">{{ n.body }}</p>
              <EvidenceGallery :items="byParty(b.id, b.event.organiser)" :organiser="b.event.organiser" />
            </div>
          </div>

          <div class="flex flex-col gap-1.5">
            <label :for="'note-' + b.id" class="font-label text-label-lg text-light-primary">Message to the parties with your ruling (optional)</label>
            <textarea :id="'note-' + b.id" v-model="notes[b.id]" rows="2" placeholder="Explain your decision. Both sides will see this." class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2 font-body text-body-md focus:border-light-primary focus:ring-1 focus:ring-light-primary"></textarea>
          </div>
          <footer class="flex flex-wrap justify-end gap-gutter-sm">
            <button type="button" :class="btn2" @click="openAsk(b)">Request more evidence</button>
            <button type="button" :class="btn2" @click="deciding = { b, payOrganiser: true }">Pay organiser</button>
            <button type="button" :class="btn1" @click="deciding = { b, payOrganiser: false }">Refund vendor</button>
          </footer>
        </article>
      </template>
    </main>
    <AppFooter />

    <ModalShell v-if="asking" title="Request more evidence" :subtitle="asking.b.event.title" icon="manage_search" @close="asking = null">
      <p class="font-body text-body-md text-light-on-surface-variant">Nobody is paid yet. Both the vendor and the organiser will see your request and can add statements, photos or videos until the deadline.</p>
      <div class="flex flex-col gap-1.5">
        <label for="ask-msg" class="font-label text-label-lg text-light-primary">What do you need to see?</label>
        <textarea id="ask-msg" v-model="asking.message" rows="4" placeholder="For example: photos of the booth as delivered, the original agreement, or the organiser's account of the power outage." class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2 font-body text-body-md focus:border-light-primary focus:ring-1 focus:ring-light-primary"></textarea>
      </div>
      <div class="flex flex-col gap-1.5">
        <label for="ask-hours" class="font-label text-label-lg text-light-primary">Deadline</label>
        <p v-if="!choices.length" class="font-body text-body-sm text-status-disputed-text">This dispute is too close to the automatic-refund date to ask for more evidence. Please rule now.</p>
        <select id="ask-hours" v-model="asking.hours" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md">
          <option v-for="h in choices" :key="h" :value="h">{{ h === 168 ? '7 days' : h + ' hours' }}</option>
        </select>
      </div>
      <template #actions>
        <button type="button" :class="btn2" @click="asking = null">Cancel</button>
        <button type="button" :class="btn1" :disabled="busy || !choices.length" @click="askMore">{{ busy ? 'Sending...' : 'Send request' }}</button>
      </template>
    </ModalShell>

    <ModalShell v-if="deciding" :title="deciding.payOrganiser ? 'Pay the organiser?' : 'Refund the vendor?'" :subtitle="deciding.b.event.title" icon="gavel" tone="warn" @close="deciding = null">
      <div class="rounded-md bg-status-disputed-bg/60 border border-status-disputed-text/25 p-gutter-md">
        <p class="font-body text-body-md text-status-disputed-text">{{ money(deciding.b.amount) }} will be sent to the {{ deciding.payOrganiser ? 'organiser' : 'vendor' }}.<template v-if="!deciding.payOrganiser"> The vendor also receives {{ money(deciding.b.event.bondShareCapped) }} from the organiser’s bond, and it counts as a lost dispute on their record.</template> This decision is final and recorded on Stellar.</p>
      </div>
      <template #actions>
        <button type="button" :class="btn2" @click="deciding = null">Cancel</button>
        <button type="button" :class="btn1" :disabled="busy" @click="decide">{{ busy ? 'Waiting for wallet...' : 'Confirm ruling' }}</button>
      </template>
    </ModalShell>
  </div>
</template>
