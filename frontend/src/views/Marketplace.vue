<script setup>
import { ref, computed, onMounted, watch } from 'vue'
import AppHeader from '../components/AppHeader.vue'
import AppFooter from '../components/AppFooter.vue'
import ModalShell from '../components/ModalShell.vue'
import { wallet, connect } from '../wallet'
import * as chain from '../chain'
import { loadBookings } from '../events'
import { act } from '../actions'
import { money, explainError } from '../chainutil'
import { useNow } from '../useNow'

const now = useNow()
const bookings = ref([])
const loading = ref(true)
const loadError = ref('')
const busy = ref(false)
const buying = ref(null)
const owned = ref(new Set())
const dayBlocked = ref(new Set())

async function load() {
  loading.value = true
  try { bookings.value = await loadBookings() } catch (e) { loadError.value = explainError(e) } finally { loading.value = false }
  await checkSlots()
}
// Events where this wallet already holds a booth, so we can disable those Buy buttons.
async function checkSlots() {
  if (!wallet.address) { owned.value = new Set(); dayBlocked.value = new Set(); return }
  const items = [...new Map(listings.value.map((b) => [b.eventId, b.event.eventTime])).entries()]
  const res = await Promise.all(items.map(async ([id, t]) => [
    await chain.hasBooth(id, wallet.address).catch(() => false),
    await chain.bookedThatDay(wallet.address, t).catch(() => false),
  ]))
  owned.value = new Set(items.filter((_, i) => res[i][0]).map(([id]) => id))
  dayBlocked.value = new Set(items.filter((_, i) => !res[i][0] && res[i][1]).map(([id]) => id))
}
onMounted(load)
watch(() => wallet.address, checkSlots)

const listings = computed(() =>
  bookings.value
    .filter((b) => b.status === 'Held' && b.listed && !b.event.cancelled && now.value < b.event.eventTime)
    .sort((a, b) => Number(a.ask - b.ask)),
)
const premium = (b) => {
  const pct = Number(((b.ask - b.amount) * 100n) / b.amount)
  return pct > 0 ? `+${pct}% over face value` : pct < 0 ? `${Math.abs(pct)}% below face value` : 'Face value'
}
const royalty = (b) => (b.ask * 500n) / 10000n

async function askToBuy(b) {
  if (!wallet.address) { await connect(); if (!wallet.address) return }
  buying.value = b
}
async function doBuy() {
  const b = buying.value
  busy.value = true
  const r = await act(() => chain.buyBooking(wallet.address, b.id, b.ask), { kind: 'buy_booking', eventId: b.eventId, bookingId: b.id, ok: 'Booking bought. It now appears in My bookings.' })
  busy.value = false
  if (r) { buying.value = null; await load() }
}
const btn1 = 'px-gutter-md py-2 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer disabled:opacity-50'
const btn2 = 'px-gutter-md py-2 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low cursor-pointer'
</script>

<template>
  <div class="min-h-screen flex flex-col bg-light-surface text-light-on-surface font-body">
    <AppHeader />
    <main class="flex-1 max-w-7xl w-full mx-auto px-5 md:px-page-x py-section-sm md:py-12 flex flex-col gap-gutter-xl">
      <section class="flex flex-col gap-gutter-lg">
        <div class="flex flex-col gap-gutter-xs">
          <h1 class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary text-balance">Marketplace</h1>
          <p class="font-body text-body-md text-light-on-surface-variant max-w-prose">Booths that vendors can no longer use, resold with the escrow protection still attached.</p>
        </div>
        <div class="flex items-start gap-gutter-md rounded-lg bg-status-held-bg/60 border border-status-held-text/20 p-gutter-md">
          <span class="material-symbols-outlined text-title-lg text-status-held-text shrink-0" aria-hidden="true">info</span>
          <p class="font-body text-body-md text-status-held-text">When you buy, you take over the booking and its refund rights. If the event is cancelled, refunds are paid at the <strong>original</strong> price, plus your share of the organiser's bond. Resale prices are capped at 150% of face value.</p>
        </div>
      </section>

      <p v-if="loading" class="py-12 text-center font-body text-body-md text-light-on-surface-variant">Loading listings from Stellar...</p>
      <div v-else-if="loadError" class="bg-light-error-container text-light-on-error-container rounded-lg p-gutter-lg">{{ loadError }}</div>
      <div v-else-if="!listings.length" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-xl text-center flex flex-col items-center gap-gutter-md">
        <span class="material-symbols-outlined text-headline-lg text-light-on-surface-variant" aria-hidden="true">storefront</span>
        <h2 class="font-headline text-title-lg text-light-primary">No booths for resale right now</h2>
        <p class="font-body text-body-md text-light-on-surface-variant">Vendors can list a booking from My bookings.</p>
        <router-link to="/events" :class="btn1">Browse events</router-link>
      </div>

      <div v-else class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-gutter-lg items-stretch">
        <article v-for="b in listings" :key="b.id" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg overflow-hidden shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col justify-between">
          <div>
            <img :src="b.event.image" :alt="b.event.title" class="w-full h-40 object-cover">
            <div class="p-gutter-lg flex flex-col gap-gutter-md">
              <div class="flex flex-col gap-1">
                <h2 class="font-headline text-title-lg text-light-primary text-balance">{{ b.event.title }}</h2>
                <p class="font-body text-body-sm text-light-on-surface-variant">{{ b.event.dateShort }} · {{ b.event.location || 'Location to be announced' }}</p>
                <span class="inline-flex items-center gap-1 font-label text-label-md" :class="b.event.tier.cls">
                  <span class="material-symbols-outlined text-title-md" style="font-variation-settings: 'FILL' 1;" aria-hidden="true">{{ b.event.tier.icon }}</span>{{ b.event.tier.label }} · Bond {{ money(b.event.bond) }}
                </span>
              </div>
              <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-1.5">
                <div class="flex items-center justify-between"><span class="font-body text-body-sm text-light-on-surface-variant">Face value</span><span class="font-label text-label-lg tabular-nums">{{ money(b.amount) }}</span></div>
                <div class="flex items-center justify-between"><span class="font-label text-label-lg text-light-primary">Asking price</span><span class="font-headline text-title-lg text-light-primary tabular-nums">{{ money(b.ask) }}</span></div>
                <span class="inline-flex self-start px-2.5 py-0.5 rounded-full bg-status-resale-bg text-status-resale-text font-label text-label-sm">{{ premium(b) }}</span>
                <span class="font-body text-body-sm text-light-on-surface-variant">{{ money(royalty(b)) }} (5%) goes to the organiser as a royalty.</span>
              </div>
            </div>
          </div>
          <footer class="px-gutter-lg pb-gutter-lg">
            <router-link v-if="b.owner === wallet.address" to="/bookings" :class="btn2" class="w-full inline-flex justify-center">Your listing</router-link>
            <button v-else-if="b.event.organiser === wallet.address" type="button" :class="btn2" class="w-full opacity-60" disabled>Organisers cannot buy their own booths</button>
            <button v-else-if="owned.has(b.eventId)" type="button" :class="btn2" class="w-full opacity-60" disabled>You already have a booth at this event</button>
            <button v-else-if="dayBlocked.has(b.eventId)" type="button" :class="btn2" class="w-full opacity-60" disabled>You already have a booth on this date</button>
            <button v-else type="button" :class="btn1" class="w-full" @click="askToBuy(b)">Buy booth</button>
          </footer>
        </article>
      </div>
    </main>
    <AppFooter />

    <ModalShell v-if="buying" title="Buy this booking?" :subtitle="buying.event.title" icon="shopping_bag" @close="buying = null">
      <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
        <div class="flex items-center justify-between"><span class="font-body text-body-sm text-light-on-surface-variant">Seller receives</span><span class="font-label text-label-lg tabular-nums">{{ money(buying.ask - royalty(buying)) }}</span></div>
        <div class="flex items-center justify-between"><span class="font-body text-body-sm text-light-on-surface-variant">Organiser royalty (5%)</span><span class="font-label text-label-lg tabular-nums">{{ money(royalty(buying)) }}</span></div>
        <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between"><span class="font-label text-label-lg text-light-primary">You pay now</span><span class="font-headline text-title-md tabular-nums">{{ money(buying.ask) }}</span></div>
      </div>
      <p class="font-body text-body-sm text-light-on-surface-variant">The {{ money(buying.amount) }} already in escrow stays put and becomes yours. If the event fails, your refund is {{ money(buying.amount) }} plus a share of the bond, not the {{ money(buying.ask) }} you pay today.</p>
      <template #actions>
        <button type="button" :class="btn2" @click="buying = null">Cancel</button>
        <button type="button" :class="btn1" :disabled="busy" @click="doBuy">{{ busy ? 'Waiting for wallet...' : 'Confirm purchase' }}</button>
      </template>
    </ModalShell>
  </div>
</template>
