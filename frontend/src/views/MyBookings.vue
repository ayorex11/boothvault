<script setup>
import { ref, computed, watch, onMounted } from 'vue'
import AppHeader from '../components/AppHeader.vue'
import AppFooter from '../components/AppFooter.vue'
import StatCard from '../components/StatCard.vue'
import StatusPill from '../components/StatusPill.vue'
import ModalShell from '../components/ModalShell.vue'
import { wallet, connect } from '../wallet'
import * as chain from '../chain'
import { api } from '../api'
import { loadBookings, refundTier } from '../events'
import { act } from '../actions'
import { money, toUnits, explainError } from '../chainutil'
import { EXPLORER } from '../config'
import { useNow } from '../useNow'

const now = useNow()
const bookings = ref([])
const txs = ref([])
const disputes = ref({})
const cancelFor = ref(null)
const loading = ref(false)
const loadError = ref('')
const busy = ref(false)
const resale = ref(null) // { b, price }

async function load() {
  if (!wallet.address) return
  loading.value = true
  loadError.value = ''
  try {
    const [all, mine, ds] = await Promise.all([loadBookings(), api('/me/tx').catch(() => []), api('/disputes').catch(() => [])])
    bookings.value = all.filter((b) => b.owner === wallet.address).sort((a, b) => b.id - a.id)
    txs.value = mine
    disputes.value = Object.fromEntries(ds.filter((d) => d.raised_by === wallet.address).map((d) => [d.booking_id, d]))
  } catch (e) {
    loadError.value = explainError(e)
  } finally {
    loading.value = false
  }
}
onMounted(load)
watch(() => wallet.address, load)

const sum = (list) => list.reduce((t, b) => t + b.amount, 0n)
const inEscrow = computed(() => bookings.value.filter((b) => ['Held', 'Disputed'].includes(b.status)))
const released = computed(() => bookings.value.filter((b) => b.status === 'Released'))
const refunded = computed(() => bookings.value.filter((b) => ['Refunded', 'Cancelled'].includes(b.status)))
const refundedSum = computed(() => refunded.value.reduce((t, b) => t + (b.status === 'Cancelled' ? b.refund : b.amount), 0n))

function pill(b) {
  if (b.status === 'Disputed') return 'disputed'
  if (b.status === 'Released') return 'released'
  if (b.status === 'Refunded') return 'refunded'
  if (b.status === 'Cancelled') return 'cancelled'
  if (b.event.cancelled) return 'cancelled'
  return b.listed ? 'resale' : 'held'
}

const pillLabel = (b) => (b.status === 'Cancelled' ? 'Cancelled by you' : '')

function can(b) {
  const e = b.event
  const held = b.status === 'Held'
  const windowEnd = e.completedAt + e.windowSecs
  return {
    resale: held && !b.listed && !e.cancelled && now.value < e.eventTime,
    delist: held && b.listed,
    dispute: held && e.completed && now.value < windowEnd,
    release: held && e.completed && now.value >= windowEnd,
    refund: held && (e.cancelled || (!e.completed && now.value > e.eventTime + e.windowSecs)),
    cancel: held && !e.cancelled && refundTier(e, now.value) !== null,
  }
}

function steps(b) {
  const e = b.event
  const started = e.cancelled || now.value >= e.eventTime
  const windowEnd = e.completedAt + e.windowSecs
  const closed = ['Released', 'Refunded', 'Cancelled'].includes(b.status)
  const byYou = b.status === 'Cancelled'
  return [
    { label: 'Booked', state: 'done' },
    { label: e.cancelled ? 'Cancelled' : 'Event day', state: byYou ? 'idle' : started ? 'done' : 'active' },
    { label: 'Dispute window', state: byYou || e.cancelled ? 'idle' : e.completed ? (closed || now.value >= windowEnd ? 'done' : 'active') : 'idle' },
    { label: b.status === 'Refunded' ? 'Refunded' : byYou ? 'Cancelled' : 'Released', state: closed ? 'done' : 'idle' },
  ]
}

function hint(b) {
  const e = b.event
  if (b.status === 'Held' && !e.cancelled && now.value < e.eventTime && refundTier(e, now.value) === null) return 'Cancelling for a refund is closed under this event’s policy. You can still list the booking for resale.'
  if (b.status === 'Cancelled') return `You cancelled this booking and received ${money(b.refund)}. The booth was released for someone else.`
  if (b.status === 'Refunded' && disputes.value[b.id]) return 'An administrator ruled in your favour. You were refunded, plus a share of the organiser’s bond.'
  if (b.status === 'Released' && disputes.value[b.id]) return 'An administrator ruled in favour of the organiser.'
  if (b.status === 'Disputed') return 'Your payment is locked until an administrator decides.'
  if (b.status === 'Held' && e.cancelled) return 'The organiser cancelled. Claim your refund plus your share of their bond.'
  if (b.status === 'Held' && !e.completed && now.value >= e.eventTime) {
    const t = new Date((e.eventTime + e.windowSecs) * 1000).toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' })
    return now.value > e.eventTime + e.windowSecs
      ? 'The organiser never confirmed the event, so you can claim a refund.'
      : `Waiting for the organiser to confirm. If they have not by ${t}, you can claim a refund.`
  }
  if (b.status === 'Held' && e.completed && now.value < e.completedAt + e.windowSecs) return 'The event is confirmed. You can raise a dispute until the window closes.'
  if (b.status === 'Held' && e.completed) return 'The dispute window has closed. The payment can now be released to the organiser.'
  return ''
}

function txFor(b) {
  const t = txs.value.find((x) => x.booking_id === b.id)
  return t ? { url: `${EXPLORER}/tx/${t.tx_hash}`, short: `${t.tx_hash.slice(0, 4)}...${t.tx_hash.slice(-4)}` } : { url: `${EXPLORER}/contract/${b.owner}`, short: 'account' }
}
const kindLabel = { claim_stale_dispute: 'Reclaimed after no ruling', cancel_booking: 'Cancelled a booking', create_event: 'Created event', book: 'Booked a booth', release: 'Released payment', refund: 'Claimed refund', raise_dispute: 'Raised dispute', list_booking: 'Listed for resale', delist_booking: 'Removed listing', buy_booking: 'Bought a booking', confirm_completion: 'Confirmed event', cancel_event: 'Cancelled event', reclaim_bond: 'Reclaimed bond', resolve: 'Resolved dispute' }

async function run(fn, meta) {
  busy.value = true
  const r = await act(fn, meta)
  busy.value = false
  if (r) await load()
  return r
}
const doRefund = (b) => run(() => chain.refund(wallet.address, b.id), { kind: 'refund', eventId: b.eventId, bookingId: b.id, ok: 'Refund sent to your wallet.' })
const doRelease = (b) => run(() => chain.release(wallet.address, b.id), { kind: 'release', eventId: b.eventId, bookingId: b.id, ok: 'Payment released to the organiser.' })
const doDelist = (b) => run(() => chain.delistBooking(wallet.address, b.id), { kind: 'delist_booking', eventId: b.eventId, bookingId: b.id, ok: 'Listing removed.' })

// ---- resale modal maths (BigInt, 7 decimals) ----
const maxAsk = computed(() => (resale.value ? (resale.value.b.amount * 15000n) / 10000n : 0n))
const askUnits = computed(() => { try { return toUnits(resale.value.price) } catch { return null } })
const askError = computed(() => {
  if (!resale.value || !resale.value.price) return ''
  const u = askUnits.value
  if (u === null) return 'Enter a valid amount.'
  if (u <= 0n) return 'Price must be above zero.'
  if (u > maxAsk.value) return `Maximum is ${money(maxAsk.value)}.`
  return ''
})
const royalty = computed(() => (askUnits.value ? (askUnits.value * 500n) / 10000n : 0n))
const canList = computed(() => resale.value && askUnits.value && !askError.value)
async function doList() {
  const { b, price } = resale.value
  if (await run(() => chain.listBooking(wallet.address, b.id, price), { kind: 'list_booking', eventId: b.eventId, bookingId: b.id, ok: 'Booking listed on the marketplace.' })) resale.value = null
}

const cancelRefund = computed(() => {
  const b = cancelFor.value
  if (!b) return 0n
  const t = refundTier(b.event, now.value)
  return t === 1 ? b.amount : t === 0.5 ? b.amount / 2n : 0n
})
async function doCancel() {
  const b = cancelFor.value
  if (await run(() => chain.cancelBooking(wallet.address, b.id), { kind: 'cancel_booking', eventId: b.eventId, bookingId: b.id, ok: 'Booking cancelled. Your refund is on its way to your wallet.' })) cancelFor.value = null
}

const btn2 = 'px-gutter-md py-2 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer disabled:opacity-50'
const btn1 = 'px-gutter-md py-2 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer disabled:opacity-50'
</script>

<template>
  <div class="min-h-screen flex flex-col bg-light-surface text-light-on-surface font-body">
    <AppHeader />
    <main class="flex-1 max-w-7xl w-full mx-auto px-5 md:px-page-x py-section-sm md:py-12 flex flex-col gap-gutter-xl">
      <section class="flex flex-col gap-gutter-lg">
        <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-gutter-md">
          <div class="flex flex-col gap-gutter-xs">
            <h1 class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary text-balance">My bookings</h1>
            <p class="font-body text-body-md text-light-on-surface-variant max-w-prose">Track your booth deposits, escrow timelines, resale listings, and refunds in one place.</p>
          </div>
          <router-link to="/events" :class="btn1" class="inline-flex items-center justify-center shrink-0">Browse events</router-link>
        </div>
        <div class="grid grid-cols-1 sm:grid-cols-3 gap-gutter-md">
          <StatCard label="Total in escrow" icon="lock" icon-class="text-status-held-text" :value="money(sum(inEscrow))" :sub="`Across ${inEscrow.length} active booking${inEscrow.length === 1 ? '' : 's'}`" />
          <StatCard label="Released to organisers" icon="check_circle" icon-class="text-status-released-text" :value="money(sum(released))" :sub="`${released.length} completed booking${released.length === 1 ? '' : 's'}`" />
          <StatCard label="Refunded" icon="replay" icon-class="text-status-refunded-text" :value="money(refundedSum)" :sub="`${refunded.length} refunded booking${refunded.length === 1 ? '' : 's'}`" />
        </div>
      </section>

      <div v-if="!wallet.address" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-xl text-center flex flex-col items-center gap-gutter-md">
        <span class="material-symbols-outlined text-headline-lg text-light-on-surface-variant" aria-hidden="true">account_balance_wallet</span>
        <h2 class="font-headline text-title-lg text-light-primary">Connect your wallet</h2>
        <p class="font-body text-body-md text-light-on-surface-variant">Your bookings are read from the blockchain using your wallet address.</p>
        <button type="button" :class="btn1" @click="connect">Connect wallet</button>
      </div>

      <p v-else-if="loading && !bookings.length" class="py-12 text-center font-body text-body-md text-light-on-surface-variant">Loading your bookings from Stellar...</p>
      <div v-else-if="loadError" class="bg-light-error-container text-light-on-error-container rounded-lg p-gutter-lg">{{ loadError }}</div>

      <div v-else class="grid grid-cols-1 lg:grid-cols-12 gap-gutter-xl items-start">
        <section class="lg:col-span-8 flex flex-col gap-gutter-lg">
          <div v-if="!bookings.length" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-xl text-center flex flex-col items-center gap-gutter-md">
            <span class="material-symbols-outlined text-headline-lg text-light-on-surface-variant" aria-hidden="true">inventory_2</span>
            <h2 class="font-headline text-title-lg text-light-primary">No bookings yet</h2>
            <p class="font-body text-body-md text-light-on-surface-variant">Reserve a booth and your deposit will show up here.</p>
            <router-link to="/events" :class="btn1">Browse events</router-link>
          </div>

          <article v-for="b in bookings" :key="b.id" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col gap-gutter-lg">
            <header class="flex flex-wrap items-start justify-between gap-gutter-md">
              <div class="flex flex-col gap-1">
                <div class="flex flex-wrap items-center gap-gutter-sm">
                  <router-link :to="'/events/' + b.eventId" class="font-headline text-title-lg text-light-primary hover:underline">{{ b.event.title }}</router-link>
                  <StatusPill :kind="pill(b)" :label="pillLabel(b)" />
                </div>
                <p class="font-body text-body-sm text-light-on-surface-variant">{{ b.event.dateShort }} · Booking #{{ b.id }}<template v-if="b.listed"> · Asking {{ money(b.ask) }}</template></p>
              </div>
              <div class="flex flex-col items-start sm:items-end gap-1.5">
                <span class="font-headline text-title-lg text-light-primary tabular-nums">{{ money(b.amount) }}</span>
                <a :href="txFor(b).url" target="_blank" rel="noopener" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/70 text-light-primary hover:bg-light-surface-container transition-colors duration-state-change">
                  <span class="material-symbols-outlined text-body-md text-status-released-text" style="font-variation-settings: 'FILL' 1;" aria-hidden="true">check_circle</span>
                  <span class="font-label text-label-sm text-light-primary">Verified on Stellar</span>
                  <span class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">{{ txFor(b).short }}</span>
                  <span class="material-symbols-outlined text-body-sm text-light-on-surface-variant" aria-hidden="true">open_in_new</span>
                </a>
              </div>
            </header>

            <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
              <ol class="grid grid-cols-2 sm:grid-cols-4 gap-gutter-sm">
                <li v-for="s in steps(b)" :key="s.label" class="flex items-center gap-2">
                  <span v-if="s.state === 'done'" class="w-5 h-5 rounded-full bg-status-released-bg text-status-released-text flex items-center justify-center shrink-0">
                    <span class="material-symbols-outlined text-body-sm" aria-hidden="true">check</span>
                  </span>
                  <span v-else-if="s.state === 'active'" class="w-5 h-5 rounded-full bg-status-held-bg text-status-held-text flex items-center justify-center shrink-0">
                    <span class="w-2 h-2 rounded-full bg-status-held-text"></span>
                  </span>
                  <span v-else class="w-5 h-5 rounded-full bg-light-surface-container-high text-light-on-surface-variant flex items-center justify-center shrink-0">
                    <span class="w-1.5 h-1.5 rounded-full bg-light-outline"></span>
                  </span>
                  <span class="font-label text-label-md" :class="s.state === 'idle' ? 'text-light-on-surface-variant' : 'text-light-primary'">{{ s.label }}</span>
                </li>
              </ol>
              <p v-if="hint(b)" class="font-body text-body-sm text-light-on-surface-variant">{{ hint(b) }}</p>
            </div>

            <footer v-if="disputes[b.id] || b.status === 'Disputed' || can(b).cancel || can(b).resale || can(b).delist || can(b).dispute || can(b).release || can(b).refund" class="pt-gutter-sm border-t border-light-outline-variant/40 flex flex-wrap items-center justify-end gap-gutter-sm">
              <router-link v-if="disputes[b.id] || b.status === 'Disputed'" :to="'/bookings/' + b.id + '/dispute/status'" :class="btn2">View dispute</router-link>
              <button v-if="can(b).cancel" type="button" :class="btn2" :disabled="busy" @click="cancelFor = b">Cancel booking</button>
              <button v-if="can(b).refund" type="button" :class="btn1" :disabled="busy" @click="doRefund(b)">Claim refund</button>
              <button v-if="can(b).release" type="button" :class="btn1" :disabled="busy" @click="doRelease(b)">Release to organiser</button>
              <button v-if="can(b).resale" type="button" :class="btn2" :disabled="busy" @click="resale = { b, price: '' }">List for resale</button>
              <button v-if="can(b).delist" type="button" :class="btn2" :disabled="busy" @click="doDelist(b)">Remove listing</button>
              <router-link v-if="can(b).dispute" :to="'/bookings/' + b.id + '/dispute'" :class="btn2">Raise a dispute</router-link>
            </footer>
          </article>
        </section>

        <aside class="lg:col-span-4 bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg shadow-[0_4px_16px_-4px_rgba(0,17,42,0.04)] flex flex-col gap-gutter-md">
          <h2 class="font-headline text-title-md text-light-primary">Recent transactions</h2>
          <p v-if="!txs.length" class="font-body text-body-sm text-light-on-surface-variant">Nothing yet. Your on-chain activity will appear here.</p>
          <ul v-else class="flex flex-col divide-y divide-light-outline-variant/40">
            <li v-for="t in txs.slice(0, 8)" :key="t.tx_hash" class="py-gutter-sm flex items-center justify-between gap-gutter-sm">
              <span class="font-body text-body-sm text-light-primary">{{ kindLabel[t.kind] || t.kind }}</span>
              <a :href="`${EXPLORER}/tx/${t.tx_hash}`" target="_blank" rel="noopener" class="font-mono text-mono-sm text-light-on-surface-variant hover:underline tabular-nums">{{ t.tx_hash.slice(0, 4) }}...{{ t.tx_hash.slice(-4) }}</a>
            </li>
          </ul>
        </aside>
      </div>
    </main>
    <AppFooter />

    <ModalShell v-if="resale" title="List booking for resale" :subtitle="resale.b.event.title" icon="sell" @close="resale = null">
      <div class="flex flex-col gap-1.5">
        <label for="ask" class="font-label text-label-lg text-light-primary">Asking price (USDC)</label>
        <input id="ask" v-model="resale.price" type="text" inputmode="decimal" placeholder="e.g. 12" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md text-light-on-surface focus:border-light-primary focus:ring-1 focus:ring-light-primary">
        <span class="font-body text-body-sm" :class="askError ? 'text-light-error' : 'text-light-on-surface-variant'">{{ askError || `You paid ${money(resale.b.amount)}. Maximum resale price is ${money(maxAsk)} (150%).` }}</span>
      </div>
      <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
        <div class="flex items-center justify-between"><span class="font-body text-body-sm text-light-on-surface-variant">Organiser royalty (5%)</span><span class="font-label text-label-lg tabular-nums">{{ money(royalty) }}</span></div>
        <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between"><span class="font-label text-label-lg text-light-primary">You receive</span><span class="font-headline text-title-md tabular-nums">{{ askUnits && !askError ? money(askUnits - royalty) : '—' }}</span></div>
      </div>
      <p class="font-body text-body-sm text-light-on-surface-variant">The buyer takes over this booking and its refund rights. If the event fails, refunds are paid at the original price.</p>
      <template #actions>
        <button type="button" :class="btn2" @click="resale = null">Cancel</button>
        <button type="button" :class="btn1" :disabled="busy || !canList" @click="doList">{{ busy ? 'Waiting for wallet...' : 'List booking' }}</button>
      </template>
    </ModalShell>

    <ModalShell v-if="cancelFor" title="Cancel this booking?" :subtitle="cancelFor.event.title" icon="event_busy" tone="warn" @close="cancelFor = null">
      <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
        <div class="flex items-center justify-between"><span class="font-body text-body-sm text-light-on-surface-variant">You paid</span><span class="font-label text-label-lg tabular-nums">{{ money(cancelFor.amount) }}</span></div>
        <div class="flex items-center justify-between"><span class="font-body text-body-sm text-light-on-surface-variant">Cancellation fee to the organiser</span><span class="font-label text-label-lg tabular-nums">{{ money(cancelFor.amount - cancelRefund) }}</span></div>
        <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between"><span class="font-label text-label-lg text-light-primary">You get back</span><span class="font-headline text-title-md tabular-nums">{{ money(cancelRefund) }}</span></div>
      </div>
      <p class="font-body text-body-sm text-light-on-surface-variant">Policy: {{ cancelFor.event.policyLabel }}. Your booth reopens for someone else, and you will not be able to book this event again. If you would rather recover more, you can list the booking for resale instead.</p>
      <template #actions>
        <button type="button" :class="btn2" @click="cancelFor = null">Keep booking</button>
        <button type="button" :class="btn1" :disabled="busy" @click="doCancel">{{ busy ? 'Waiting for wallet...' : 'Cancel booking' }}</button>
      </template>
    </ModalShell>
  </div>
</template>
