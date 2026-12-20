<script setup>
import { ref, computed, watch, onMounted } from 'vue'
import AppHeader from '../components/AppHeader.vue'
import AppFooter from '../components/AppFooter.vue'
import StatCard from '../components/StatCard.vue'
import StatusPill from '../components/StatusPill.vue'
import ModalShell from '../components/ModalShell.vue'
import { wallet, connect } from '../wallet'
import * as chain from '../chain'
import { loadEvents, loadBookings, tierOf } from '../events'
import { act } from '../actions'
import { money, explainError } from '../chainutil'
import { useNow } from '../useNow'

const now = useNow()
const events = ref([])
const bookings = ref([])
const stats = ref({ completed: 0, cancelled: 0, lostDisputes: 0, eventsCreated: 0 })
const loading = ref(false)
const loadError = ref('')
const busy = ref(false)
const cancelFor = ref(null)

async function load() {
  if (!wallet.address) return
  loading.value = true
  loadError.value = ''
  try {
    const evs = await loadEvents()
    const [bks, st] = await Promise.all([loadBookings(evs), chain.getStats(wallet.address)])
    events.value = evs
    bookings.value = bks
    stats.value = st
  } catch (e) {
    loadError.value = explainError(e)
  } finally {
    loading.value = false
  }
}
onMounted(load)
watch(() => wallet.address, load)

const mine = computed(() => events.value.filter((e) => e.organiser === wallet.address).sort((a, b) => b.id - a.id))
const myBookings = computed(() => bookings.value.filter((b) => mine.value.some((e) => e.id === b.eventId)))
const sum = (list) => list.reduce((t, b) => t + b.amount, 0n)
const held = computed(() => myBookings.value.filter((b) => ['Held', 'Disputed'].includes(b.status)))
const released = computed(() => myBookings.value.filter((b) => b.status === 'Released'))
const windowEnd = (e) => e.completedAt + e.windowSecs
const active = computed(() => mine.value.filter((e) => !e.cancelled && (!e.completed || now.value < windowEnd(e))))
const awaiting = computed(() => active.value.filter((e) => !e.completed && now.value >= e.eventTime))
const stakedEvents = computed(() => mine.value.filter((e) => e.bond > 0n && !e.bondClaimed && !(e.cancelled && e.booked > 0)))
const stakedTotal = computed(() => stakedEvents.value.reduce((t, e) => t + e.bond, 0n))

const openDisputes = computed(() => myBookings.value.filter((b) => b.status === 'Disputed'))
const shortAddr = (a) => `${a.slice(0, 4)}...${a.slice(-4)}`
const tier = computed(() => tierOf(stats.value))
const tierHint = computed(() => {
  const s = stats.value
  if (s.cancelled || s.lostDisputes) return 'A cancellation or a lost dispute is on your record. Complete events cleanly to rebuild trust.'
  if (s.completed >= 3) return 'You have reached the top tier. Keep completing events without cancellations.'
  const n = 3 - s.completed
  return `Complete ${n} more event${n === 1 ? '' : 's'} without cancellations or lost disputes to reach Verified.`
})

const heldFor = (e) => bookings.value.filter((b) => b.eventId === e.id && ['Held', 'Disputed'].includes(b.status))
const timedOut = (e) => !e.completed && now.value > e.eventTime + e.windowSecs

function rowStatus(e) {
  if (e.cancelled) return ['cancelled', 'Cancelled']
  if (e.completed) return now.value < windowEnd(e) ? ['held', 'Dispute window'] : ['released', 'Completed']
  if (timedOut(e)) return ['disputed', 'Missed deadline']
  if (now.value >= e.eventTime) return ['disputed', 'Awaiting confirmation']
  return ['held', 'Upcoming']
}
function bondText(e) {
  if (e.bondTotal === 0n) return 'No bond'
  if (e.bondClaimed) return 'Returned'
  if ((e.cancelled || timedOut(e)) && e.booked > 0) return 'Paid to vendors'
  if (e.bondSlashed > 0n) return `${money(e.bond)} left (${money(e.bondSlashed)} paid to vendors)`
  return `Staked (${money(e.bond)})`
}
function can(e) {
  const passed = e.completed && now.value >= windowEnd(e)
  return {
    confirm: !e.cancelled && !e.completed && now.value >= e.eventTime && now.value <= e.eventTime + e.windowSecs,
    cancel: !e.cancelled && !e.completed,
    release: passed ? bookings.value.filter((b) => b.eventId === e.id && b.status === 'Held').length : 0,
    reclaim: e.bond > 0n && !e.bondClaimed && ((passed && e.openDisputes === 0) || ((e.cancelled || timedOut(e)) && e.booked === 0)),
  }
}

async function run(fn, meta) {
  busy.value = true
  const r = await act(fn, meta)
  busy.value = false
  if (r) await load()
  return r
}
const doConfirm = (e) => run(() => chain.confirmCompletion(wallet.address, e.id), { kind: 'confirm_completion', eventId: e.id, ok: 'Event confirmed. The dispute window is now open.' })
const doReclaim = (e) => run(() => chain.reclaimBond(wallet.address, e.id), { kind: 'reclaim_bond', eventId: e.id, ok: 'Bond returned to your wallet.' })
async function doCancel() {
  const e = cancelFor.value
  if (await run(() => chain.cancelEvent(wallet.address, e.id), { kind: 'cancel_event', eventId: e.id, ok: 'Event cancelled. Vendors can now claim refunds and your bond.' })) cancelFor.value = null
}
async function doRelease(e) {
  const list = bookings.value.filter((b) => b.eventId === e.id && b.status === 'Held')
  busy.value = true
  for (const [i, b] of list.entries()) {
    const r = await act(() => chain.release(wallet.address, b.id), { kind: 'release', eventId: e.id, bookingId: b.id, ok: `Released payment ${i + 1} of ${list.length}.` })
    if (!r) break
  }
  busy.value = false
  await load()
}

const btn2 = 'px-gutter-lg py-2.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low cursor-pointer'
const btnDanger = 'px-gutter-lg py-2.5 rounded bg-status-cancelled-text text-on-accent font-label text-label-lg hover:opacity-90 cursor-pointer disabled:opacity-50'
const rowPrimary = 'px-3 py-1.5 rounded bg-accent text-on-accent font-label text-label-md hover:bg-light-secondary transition-colors duration-state-change cursor-pointer disabled:opacity-50'
const rowGhost = 'px-3 py-1.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-md hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer disabled:opacity-50'
</script>

<template>
  <div class="min-h-screen flex flex-col bg-light-surface text-light-on-surface font-body">
    <AppHeader />
    <main class="flex-1 max-w-7xl w-full mx-auto px-5 md:px-page-x py-section-sm md:py-12 flex flex-col gap-gutter-xl">
      <section class="flex flex-col gap-gutter-lg">
        <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-gutter-md">
          <div class="flex flex-col gap-gutter-xs">
            <h1 class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary text-balance">Organiser dashboard</h1>
            <p class="font-body text-body-md text-light-on-surface-variant max-w-prose">Manage your market events, track vendor escrow balances, and release or reclaim your staked bonds.</p>
          </div>
          <router-link to="/organiser/new" class="inline-flex items-center justify-center gap-gutter-sm px-gutter-lg py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change shrink-0 cursor-pointer">
            <span class="material-symbols-outlined text-title-md" aria-hidden="true">add</span>
            <span>Create event</span>
          </router-link>
        </div>
        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-gutter-md">
          <StatCard label="Active events" icon="event" :value="String(active.length)" :sub="`${active.length - awaiting.length} upcoming · ${awaiting.length} awaiting confirmation`" />
          <StatCard label="Vendor payments held" icon="lock" icon-class="text-status-held-text" :value="money(sum(held))" :sub="`Across ${held.length} booked booth${held.length === 1 ? '' : 's'}`" />
          <StatCard label="Released funds" icon="check_circle" icon-class="text-status-released-text" :value="money(sum(released))" :sub="`From ${released.length} released booking${released.length === 1 ? '' : 's'}`" />
          <StatCard label="Bond staked" icon="shield" icon-class="text-accent" :value="money(stakedTotal)" :sub="`Across ${stakedEvents.length} event${stakedEvents.length === 1 ? '' : 's'}`" />
        </div>
      </section>

      <div v-if="!wallet.address" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-xl text-center flex flex-col items-center gap-gutter-md">
        <span class="material-symbols-outlined text-headline-lg text-light-on-surface-variant" aria-hidden="true">account_balance_wallet</span>
        <h2 class="font-headline text-title-lg text-light-primary">Connect your wallet</h2>
        <p class="font-body text-body-md text-light-on-surface-variant">Your events and escrow balances are read from the blockchain using your wallet address.</p>
        <button type="button" class="px-gutter-lg py-2.5 rounded bg-accent text-on-accent font-label text-label-lg cursor-pointer" @click="connect">Connect wallet</button>
      </div>
      <p v-else-if="loading && !events.length" class="py-12 text-center font-body text-body-md text-light-on-surface-variant">Loading your events from Stellar...</p>
      <div v-else-if="loadError" class="bg-light-error-container text-light-on-error-container rounded-lg p-gutter-lg">{{ loadError }}</div>

      <template v-else>
        <section v-if="openDisputes.length" class="rounded-lg border border-status-disputed-text/30 bg-status-disputed-bg/60 p-gutter-lg flex flex-col gap-gutter-md">
          <div class="flex items-center gap-gutter-sm text-status-disputed-text">
            <span class="material-symbols-outlined text-title-lg" aria-hidden="true">gavel</span>
            <h2 class="font-headline text-title-lg">{{ openDisputes.length }} dispute{{ openDisputes.length === 1 ? '' : 's' }} need{{ openDisputes.length === 1 ? 's' : '' }} your response</h2>
          </div>
          <p class="font-body text-body-md text-status-disputed-text">A vendor disputed a booking at your event. Their payment is locked until the administrator rules. Add your side and any evidence so the decision is fair.</p>
          <ul class="flex flex-col gap-gutter-sm">
            <li v-for="b in openDisputes" :key="b.id" class="flex flex-wrap items-center justify-between gap-gutter-sm rounded-md bg-light-surface-container-lowest border border-light-outline-variant/60 px-gutter-md py-gutter-sm">
              <span class="font-body text-body-md text-light-primary">{{ b.event.title }} · Booking #{{ b.id }} · {{ money(b.amount) }} · vendor {{ shortAddr(b.owner) }}</span>
              <router-link :to="'/bookings/' + b.id + '/dispute/status'" class="px-3 py-1.5 rounded bg-accent text-on-accent font-label text-label-md hover:bg-light-secondary">Respond</router-link>
            </li>
          </ul>
        </section>
        <section class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col lg:flex-row lg:items-center justify-between gap-gutter-lg">
          <div class="flex flex-col gap-gutter-sm">
            <div class="flex flex-wrap items-center gap-gutter-sm">
              <h2 class="font-headline text-title-lg text-light-primary">Organiser trust score</h2>
              <span class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-light-surface-container-low" :class="tier.cls">
                <span class="material-symbols-outlined text-body-md" aria-hidden="true">{{ tier.icon }}</span>
                <span class="font-label text-label-md">{{ tier.label }}</span>
              </span>
            </div>
            <p class="font-body text-body-md text-light-on-surface-variant max-w-2xl">{{ tierHint }}</p>
          </div>
          <div class="grid grid-cols-3 gap-gutter-md sm:gap-gutter-xl shrink-0 pt-gutter-sm lg:pt-0 border-t lg:border-t-0 lg:border-l border-light-outline-variant/50 lg:pl-gutter-xl">
            <div class="flex flex-col gap-0.5"><span class="font-headline text-headline-md text-light-primary tabular-nums">{{ stats.completed }}</span><span class="font-body text-body-sm text-light-on-surface-variant">Completed</span></div>
            <div class="flex flex-col gap-0.5"><span class="font-headline text-headline-md text-light-primary tabular-nums">{{ stats.cancelled }}</span><span class="font-body text-body-sm text-light-on-surface-variant">Cancelled</span></div>
            <div class="flex flex-col gap-0.5"><span class="font-headline text-headline-md text-light-primary tabular-nums">{{ stats.lostDisputes }}</span><span class="font-body text-body-sm text-light-on-surface-variant">Disputes lost</span></div>
          </div>
        </section>

        <section class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] overflow-hidden">
          <div class="px-gutter-lg py-gutter-md flex items-center justify-between border-b border-light-outline-variant/60">
            <h2 class="font-headline text-title-lg text-light-primary">Your events</h2>
            <span class="font-label text-label-md text-light-on-surface-variant">{{ mine.length }} total</span>
          </div>
          <div v-if="!mine.length" class="p-gutter-xl text-center flex flex-col items-center gap-gutter-md">
            <span class="material-symbols-outlined text-headline-lg text-light-on-surface-variant" aria-hidden="true">event</span>
            <p class="font-body text-body-md text-light-on-surface-variant">You have not created any events yet.</p>
            <router-link to="/organiser/new" class="px-gutter-lg py-2.5 rounded bg-accent text-on-accent font-label text-label-lg">Create your first event</router-link>
          </div>
          <div v-else class="overflow-x-auto">
            <table class="w-full text-left border-collapse">
              <thead>
                <tr class="bg-light-surface-container-low border-b border-light-outline-variant/60">
                  <th scope="col" class="px-gutter-lg py-3.5 font-label text-label-md text-light-on-surface-variant">Event</th>
                  <th scope="col" class="px-gutter-md py-3.5 font-label text-label-md text-light-on-surface-variant">Date</th>
                  <th scope="col" class="px-gutter-md py-3.5 font-label text-label-md text-light-on-surface-variant">Booths sold</th>
                  <th scope="col" class="px-gutter-md py-3.5 font-label text-label-md text-light-on-surface-variant">Escrow held</th>
                  <th scope="col" class="px-gutter-md py-3.5 font-label text-label-md text-light-on-surface-variant">Bond status</th>
                  <th scope="col" class="px-gutter-md py-3.5 font-label text-label-md text-light-on-surface-variant">Status</th>
                  <th scope="col" class="px-gutter-lg py-3.5 text-right font-label text-label-md text-light-on-surface-variant">Actions</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-light-outline-variant/40">
                <tr v-for="e in mine" :key="e.id" class="hover:bg-light-surface-container-low/50 transition-colors duration-state-change">
                  <td class="px-gutter-lg py-gutter-md">
                    <div class="flex flex-col gap-0.5">
                      <router-link :to="'/events/' + e.id" class="font-headline text-title-md text-light-primary hover:underline">{{ e.title }}</router-link>
                      <span class="font-body text-body-sm text-light-on-surface-variant">{{ e.location || 'No location set' }}</span>
                    </div>
                  </td>
                  <td class="px-gutter-md py-gutter-md whitespace-nowrap font-body text-body-sm">{{ e.dateShort }}<br><span class="text-light-on-surface-variant">{{ e.timeStr }}</span></td>
                  <td class="px-gutter-md py-gutter-md whitespace-nowrap font-body text-body-sm tabular-nums">{{ e.booked }} / {{ e.capacity }}</td>
                  <td class="px-gutter-md py-gutter-md whitespace-nowrap font-label text-label-lg text-light-primary tabular-nums">{{ money(heldFor(e).reduce((t, b) => t + b.amount, 0n)) }}</td>
                  <td class="px-gutter-md py-gutter-md whitespace-nowrap font-body text-body-sm text-light-on-surface-variant tabular-nums">{{ bondText(e) }}</td>
                  <td class="px-gutter-md py-gutter-md whitespace-nowrap"><StatusPill :kind="rowStatus(e)[0]" :label="rowStatus(e)[1]" /></td>
                  <td class="px-gutter-lg py-gutter-md whitespace-nowrap text-right">
                    <div class="inline-flex flex-wrap items-center justify-end gap-gutter-sm">
                      <button v-if="can(e).confirm" type="button" :class="rowPrimary" :disabled="busy" @click="doConfirm(e)">Confirm completion</button>
                      <button v-if="can(e).release" type="button" :class="rowPrimary" :disabled="busy" @click="doRelease(e)">Release {{ can(e).release }} payment{{ can(e).release === 1 ? '' : 's' }}</button>
                      <button v-if="can(e).reclaim" type="button" :class="rowPrimary" :disabled="busy" @click="doReclaim(e)">Reclaim bond</button>
                      <button v-if="can(e).cancel" type="button" :class="rowGhost" class="!text-status-cancelled-text" :disabled="busy" @click="cancelFor = e">Cancel event</button>
                    </div>
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>
      </template>
    </main>
    <AppFooter />

    <ModalShell v-if="cancelFor" title="Cancel event?" :subtitle="cancelFor.title" icon="warning" tone="danger" @close="cancelFor = null">
      <div class="rounded-md bg-status-cancelled-bg/60 border border-status-cancelled-text/25 p-gutter-md">
        <p class="font-body text-body-md text-status-cancelled-text">All booked vendors can claim a full refund, and your staked bond is shared equally among them. This cannot be undone, and it counts against your trust score.</p>
      </div>
      <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
        <div class="flex items-center justify-between"><span class="font-body text-body-sm text-light-on-surface-variant">Vendor refunds ({{ cancelFor.booked }} booth{{ cancelFor.booked === 1 ? '' : 's' }})</span><span class="font-label text-label-lg tabular-nums">{{ money(cancelFor.price * BigInt(cancelFor.booked)) }}</span></div>
        <div class="flex items-center justify-between"><span class="font-body text-body-sm text-light-on-surface-variant">Bond shared with vendors</span><span class="font-label text-label-lg text-status-cancelled-text tabular-nums">{{ cancelFor.booked ? money(cancelFor.bond) : money(0n) }}</span></div>
        <p v-if="!cancelFor.booked" class="font-body text-body-sm text-light-on-surface-variant">Nobody has booked yet, so there is no penalty and you can reclaim your bond afterwards.</p>
      </div>
      <template #actions>
        <button type="button" :class="btn2" @click="cancelFor = null">Keep event</button>
        <button type="button" :class="btnDanger" :disabled="busy" @click="doCancel">{{ busy ? 'Waiting for wallet...' : 'Confirm cancellation' }}</button>
      </template>
    </ModalShell>
  </div>
</template>
