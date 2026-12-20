<!-- Ported from Stitch: boothvault_event_detail -->
<template>
<div v-if="!ev" class="min-h-screen bg-light-surface">
  <AppHeader />
  <p class="py-24 text-center font-body text-body-md text-light-on-surface-variant">{{ loadMsg }}</p>
</div>
<template v-else>
<div class="min-h-screen flex flex-col">

    <!-- Top Navigation Bar (Shared App Shell) -->
    <AppHeader />

    <main id="top" class="flex-1 max-w-7xl w-full mx-auto px-5 md:px-page-x py-gutter-xl md:py-12 flex flex-col gap-gutter-lg">

      <!-- Breadcrumb Back Link -->
      <div>
        <router-link to="/events" class="inline-flex items-center gap-1.5 font-label text-label-lg text-light-on-surface-variant hover:text-light-primary transition-colors duration-state-change">
          <span class="material-symbols-outlined text-title-md" aria-hidden="true">arrow_back</span>
          <span data-design-text-token="label-lg">Back to events</span>
        </router-link>
      </div>

      <!-- Two-Column Event Detail Layout -->
      <div class="grid grid-cols-1 lg:grid-cols-12 gap-gutter-xl items-start">

        <!-- Left Side: Hero Image, Title, Description, Date, Location, Organiser Card -->
        <div class="lg:col-span-7 flex flex-col gap-gutter-xl">

          <!-- Hero Image -->
          <div class="rounded-lg overflow-hidden bg-light-surface-container border border-light-outline-variant/60 shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)]">
            <img :src="ev.image" :alt="ev.title" class="w-full h-64 sm:h-80 md:h-96 object-cover">
          </div>

          <!-- Event Header & Key Metadata -->
          <section class="flex flex-col gap-gutter-md">
            <div class="flex flex-wrap items-center gap-gutter-sm">
              <span class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-accent-soft text-on-accent-soft font-label text-label-md">
                <span data-design-text-token="label-md">{{ ev.category || 'Market' }}</span>
              </span>
              <!-- COMPONENT: badge-status-held -->
              <span data-component-id="badge-status-held" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-held-bg text-status-held-text font-label text-label-md">
                <span class="w-1.5 h-1.5 rounded-full bg-status-held-text" aria-hidden="true"></span>
                <span data-design-text-token="label-md">{{ ev.statusLabel }}</span>
              </span>
            </div>

            <h1 data-design-text-token="headline-lg" class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary text-balance">{{ ev.title }}</h1>

            <!-- Date & Location Strip -->
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-gutter-md p-gutter-md rounded-lg bg-light-surface-container-low border border-light-outline-variant/60">
              <div class="flex items-start gap-gutter-sm">
                <span class="material-symbols-outlined text-title-lg text-accent shrink-0 mt-0.5" aria-hidden="true">calendar_today</span>
                <div class="flex flex-col">
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant uppercase tracking-wider">Date &amp; time</span>
                  <span data-design-text-token="title-md" class="font-body text-title-md text-light-primary">{{ ev.dateLong }}</span>
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Starts at {{ ev.timeStr }}</span>
                </div>
              </div>
              <div class="flex items-start gap-gutter-sm">
                <span class="material-symbols-outlined text-title-lg text-accent shrink-0 mt-0.5" aria-hidden="true">location_on</span>
                <div class="flex flex-col">
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant uppercase tracking-wider">Location</span>
                  <span data-design-text-token="title-md" class="font-body text-title-md text-light-primary">{{ ev.location || 'Location to be announced' }}</span>
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Hosted on Stellar testnet</span>
                </div>
              </div>
            </div>

            <!-- Event Description -->
            <div class="flex flex-col gap-gutter-sm pt-gutter-xs">
              <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">About this event</h2>
              <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant max-w-prose text-pretty">
                {{ ev.description || 'The organiser has not added a description yet.' }}
              </p>
              <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant max-w-prose text-pretty">
                Your booth fee is held in escrow by the smart contract until the event is confirmed and the dispute window closes.
              </p>
            </div>
          </section>

          <!-- Organiser Card with Trust Badge & Stats -->
          <section aria-labelledby="organiser-card-heading">
            <!-- COMPONENT: card-elevated -->
            <article data-component-id="card-elevated" data-component-type="card" data-component-variant="elevated" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col gap-gutter-md">
              <div class="flex flex-wrap items-start justify-between gap-gutter-md">
                <div class="flex items-center gap-gutter-md">
                  <div class="w-12 h-12 rounded-full bg-light-primary text-light-on-primary flex items-center justify-center font-headline text-title-lg shrink-0">{{ ev.initials }}</div>
                  <div class="flex flex-col gap-0.5">
                    <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant uppercase tracking-wider">Event organiser</span>
                    <h2 id="organiser-card-heading" data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">{{ shortAddr(ev.organiser) }}</h2>
                  </div>
                </div>

                <!-- COMPONENT: chip-stellar-verified -->
                <a :href="ev.txUrl" target="_blank" rel="noopener" data-component-id="chip-stellar-verified" data-component-type="chip" data-component-variant="assist" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/70 text-light-primary hover:bg-light-surface-container transition-colors duration-state-change">
                  <span class="material-symbols-outlined text-body-md text-status-released-text" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">check_circle</span>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-primary">Verified on Stellar</span>
                  <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">{{ ev.txShort }}</span>
                  <span class="material-symbols-outlined text-body-sm text-light-on-surface-variant" aria-hidden="true">open_in_new</span>
                </a>
              </div>

              <!-- Trust Badge + Stats -->
              <div class="flex flex-wrap items-center justify-between gap-gutter-md pt-gutter-sm border-t border-light-outline-variant/40">
                <!-- COMPONENT: badge-trust-verified -->
                <div data-component-id="badge-trust-verified" data-component-type="badge" data-component-variant="trust" class="inline-flex flex-wrap items-center gap-gutter-sm px-3 py-1.5 rounded-full bg-light-surface-container-low border border-light-outline-variant/60">
                  <span class="inline-flex items-center gap-1  font-label text-label-md" :class="ev.tier.cls">
                    <span class="material-symbols-outlined text-title-md" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">{{ ev.tier.icon }}</span>
                    <span data-design-text-token="label-md">{{ ev.tier.label }}</span>
                  </span>
                  <span class="text-light-outline-variant" aria-hidden="true">·</span>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant tabular-nums">{{ ev.stats.completed }} completed · {{ ev.stats.cancelled }} cancelled · {{ ev.stats.lostDisputes }} disputes</span>
                </div>

                <div class="flex items-center gap-gutter-xs">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Staked bond:</span>
                  <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary tabular-nums">{{ money(ev.bond) }}</span>
                </div>
              </div>
            </article>
          </section>

        </div>

        <!-- Right Side: Sticky Booking Card -->
        <aside class="lg:col-span-5 lg:sticky lg:top-28 flex flex-col gap-gutter-md">
          <!-- COMPONENT: card-action -->
          <article data-component-id="card-action" data-component-type="card" data-component-variant="action" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_12px_32px_-8px_rgba(0,17,42,0.08)] flex flex-col gap-gutter-lg">
            <!-- Price & Booths Left -->
            <header class="flex flex-col gap-gutter-md">
              <div class="flex items-baseline justify-between gap-gutter-sm">
                <div class="flex flex-col">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Booth reservation fee</span>
                  <span data-design-text-token="headline-lg" class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary tabular-nums">{{ money(ev.price) }}</span>
                </div>
                <span data-design-text-token="label-md" class="font-label text-label-md text-status-released-text bg-status-released-bg px-3 py-1 rounded-full">Escrow protected</span>
              </div>

              <!-- Booths left progress -->
              <div class="flex flex-col gap-1.5">
                <div class="flex items-center justify-between gap-gutter-sm">
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary tabular-nums">{{ ev.soldOut ? 'All booths taken' : ev.left + ' of ' + ev.capacity + ' booths left' }}</span>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant tabular-nums">{{ ev.pct }}% booked</span>
                </div>
                <div class="w-full h-2 rounded-full bg-light-surface-container-high overflow-hidden" role="progressbar" aria-valuenow="70" aria-valuemin="0" aria-valuemax="100" aria-label="Booth availability">
                  <div class="h-full rounded-full bg-accent " :style="{ width: ev.pct + '%' }"></div>
                </div>
              </div>
            </header>

            <!-- How Your Money Is Protected -->
            <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
              <h2 data-design-text-token="title-md" class="font-body text-title-md text-light-primary">How your money is protected</h2>
              <ul class="flex flex-col gap-2.5">
                <li class="flex items-start gap-2.5">
                  <span class="material-symbols-outlined text-title-md text-status-released-text shrink-0 mt-0.5" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">lock</span>
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Held safely in escrow until the event ends</span>
                </li>
                <li class="flex items-start gap-2.5">
                  <span class="material-symbols-outlined text-title-md text-status-released-text shrink-0 mt-0.5" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">shield</span>
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Full refund plus a share of the organiser&#39;s bond if the event is cancelled</span>
                </li>
                <li class="flex items-start gap-2.5">
                  <span class="material-symbols-outlined text-title-md text-status-released-text shrink-0 mt-0.5" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">schedule</span>
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">{{ ev.windowLabel }} dispute window after the event before funds release</span>
                </li>
                <li class="flex items-start gap-2.5">
                  <span class="material-symbols-outlined text-title-md text-status-released-text shrink-0 mt-0.5" aria-hidden="true">event_busy</span>
                  <span class="font-body text-body-sm text-light-on-surface-variant">{{ ev.policyLabel }}</span>
                </li>
              </ul>
            </div>

            <!-- Primary CTA -->
            <!-- COMPONENT: button-primary -->
            <button data-component-id="button-primary" data-component-type="button" data-component-variant="primary" type="button" @click="onCta" :disabled="!canCta" class="w-full inline-flex items-center justify-center gap-gutter-sm px-gutter-lg py-3.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary active:scale-[0.99] focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent transition-colors duration-state-change ease-state-change cursor-pointer">
              <span data-design-text-token="label-lg">{{ ctaLabel }}</span>
            </button>

            <!-- Collapsible Payment Agreement -->
            <div class="border-t border-light-outline-variant/50 pt-gutter-md">
              <button id="agreement-toggle" type="button" aria-expanded="false" aria-controls="agreement-content" @click="agreementOpen = !agreementOpen" class="w-full flex items-center justify-between gap-gutter-sm text-left py-1 cursor-pointer group">
                <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary group-hover:text-accent transition-colors duration-state-change">Payment agreement</span>
                <span id="agreement-chevron" class="material-symbols-outlined text-title-lg text-light-on-surface-variant transition-transform duration-state-change" aria-hidden="true">{{ agreementOpen ? 'expand_less' : 'expand_more' }}</span>
              </button>
              <div v-show="agreementOpen" id="agreement-content" class="pt-gutter-sm flex flex-col gap-2">
                <div class="flex items-center justify-between gap-gutter-sm">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Dispute window length</span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary">{{ ev.windowLabel }} after event end</span>
                </div>
                <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant text-pretty">
                  If the organiser cancels before check-in, your {{ money(ev.price) }} deposit is refunded automatically along with an equal share of the {{ money(ev.bond) }} organiser bond. If no dispute is raised within {{ ev.windowLabel }} after the event closes, funds release to the organiser.
                </p>
              </div>
            </div>
          </article>
        </aside>

      </div>

    </main>

    <!-- Footer (Shared App Shell) -->
    <footer class="bg-light-surface-container-lowest border-t border-light-outline-variant/60 py-gutter-xl">
      <div class="max-w-7xl mx-auto px-5 md:px-page-x flex flex-col sm:flex-row items-start sm:items-center justify-between gap-gutter-md">
        <div class="flex items-center gap-gutter-sm">
          <span data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">BoothVault</span>
          <span class="text-light-outline-variant" aria-hidden="true">·</span>
          <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Event booth escrow built for local markets</span>
        </div>

        <div class="flex flex-wrap items-center gap-gutter-sm">
          <span class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/60">
            <span class="w-2 h-2 rounded-full bg-status-released-text" aria-hidden="true"></span>
            <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary">Testnet demo</span>
            <span class="text-light-outline-variant" aria-hidden="true">·</span>
            <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant">Stellar Testnet</span>
          </span>
        </div>
      </div>
    </footer>

  </div>

  <!-- Interactive Wallet Confirmation Modal (hidden by default on this frame; open on click) -->
  <div v-if="showModal" id="confirm-modal" role="dialog" aria-modal="true" aria-labelledby="modal-title" class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-light-scrim/50">
    <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg max-w-md w-full p-gutter-xl shadow-[0_24px_48px_-12px_rgba(0,17,42,0.18)] flex flex-col gap-gutter-lg">
      <div class="flex items-start justify-between gap-gutter-md">
        <div class="flex flex-col gap-1">
          <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant uppercase tracking-wider">Wallet confirmation</span>
          <h2 id="modal-title" data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary">Confirm booth deposit</h2>
        </div>
        <button type="button" @click="showModal = false" aria-label="Close modal" class="inline-flex items-center justify-center w-9 h-9 rounded-full hover:bg-light-surface-container-low text-light-on-surface-variant cursor-pointer">
          <span class="material-symbols-outlined text-title-lg" aria-hidden="true">close</span>
        </button>
      </div>

      <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-md">
        <div class="flex items-center justify-between gap-gutter-sm">
          <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Amount</span>
          <span data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">{{ money(ev.price) }}</span>
        </div>
        <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
          <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Destination</span>
          <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary">BoothVault escrow contract ({{ CONTRACT_ID.slice(0, 4) }}...{{ CONTRACT_ID.slice(-4) }})</span>
        </div>
        <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
          <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Network fee</span>
          <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">Shown in your wallet</span>
        </div>
      </div>

      <div class="grid grid-cols-2 gap-gutter-md">
        <button type="button" @click="showModal = false" class="inline-flex items-center justify-center px-gutter-md py-3 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low cursor-pointer">
          <span data-design-text-token="label-lg">Cancel</span>
        </button>
        <button type="button" @click="confirmBooking" :disabled="busy" class="inline-flex items-center justify-center px-gutter-md py-3 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary cursor-pointer">
          <span data-design-text-token="label-lg">{{ busy ? 'Waiting for wallet...' : 'Confirm' }}</span>
        </button>
      </div>
    </div>
  </div>
</template>
</template>

<script setup>
import { ref, computed, onMounted, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import AppHeader from '../components/AppHeader.vue'
import { wallet, connect } from '../wallet'
import * as chain from '../chain'
import { money, explainError } from '../chainutil'
import { loadEvent, recordTx } from '../events'
import { notify } from '../ui'
import { EXPLORER, CONTRACT_ID } from '../config'

const route = useRoute()
const router = useRouter()
const id = Number(route.params.id)
const ev = ref(null)
const loadMsg = ref('Loading event from Stellar...')
const showModal = ref(false)
const agreementOpen = ref(false)
const busy = ref(false)
const hasBooth = ref(false)
const hasDay = ref(false)
const shortAddr = (a) => (a ? `${a.slice(0, 4)}...${a.slice(-4)}` : '')

async function load() {
  try {
    ev.value = await loadEvent(id)
    if (!ev.value) loadMsg.value = 'We could not find that event.'
    await checkBooth()
  } catch (e) { loadMsg.value = explainError(e) }
}
async function checkBooth() {
  if (!ev.value || !wallet.address) { hasBooth.value = false; hasDay.value = false; return }
  hasBooth.value = await chain.hasBooth(id, wallet.address).catch(() => false)
  hasDay.value = await chain.bookedThatDay(wallet.address, ev.value.eventTime).catch(() => false)
}
onMounted(load)
watch(() => wallet.address, checkBooth)

const isOrganiser = computed(() => !!ev.value && wallet.address === ev.value.organiser)
const canBook = computed(() => ev.value && !ev.value.soldOut && !ev.value.closed && !isOrganiser.value && !hasBooth.value && !hasDay.value)
const canCta = computed(() => isOrganiser.value || canBook.value)
function onCta() { if (isOrganiser.value) router.push('/organiser'); else openBooking() }
const ctaLabel = computed(() => {
  const e = ev.value
  if (!e) return ''
  if (isOrganiser.value) return 'Manage event'
  if (hasBooth.value) return 'You already have a booth here'
  if (hasDay.value) return 'You already have a booth on this date'
  if (e.cancelled) return 'Event cancelled'
  if (e.closed) return 'Booking closed'
  if (e.soldOut) return 'Sold out'
  return `Reserve booth and deposit ${money(e.price)}`
})

async function openBooking() {
  if (!wallet.address) { await connect(); if (!wallet.address) return }
  showModal.value = true
}

async function confirmBooking() {
  busy.value = true
  try {
    notify('Approve the deposit in your wallet.', { sticky: true })
    const { hash, value: bookingId } = await chain.book(wallet.address, id)
    await recordTx(hash, 'book', id, bookingId)
    showModal.value = false
    notify('Booth reserved. Your payment is held in escrow.', { type: 'success', link: `${EXPLORER}/tx/${hash}` })
    await load()
  } catch (e) {
    console.error('[booking]', e)
    notify(explainError(e), { type: 'error' })
  } finally {
    busy.value = false
  }
}
</script>
