<!-- Ported from Stitch: boothvault_browse_events -->
<template>
<div class="min-h-screen flex flex-col">

    <!-- Top Navigation Bar (Shared App Shell) -->
    <AppHeader />

    <main id="top" class="flex-1 max-w-7xl w-full mx-auto px-5 md:px-page-x py-section-sm md:py-12 flex flex-col gap-gutter-xl">

      <!-- Page Heading & Search + Filter Bar -->
      <section aria-labelledby="browse-heading" class="flex flex-col gap-gutter-lg">
        <div class="flex flex-col md:flex-row md:items-end justify-between gap-gutter-md">
          <div class="flex flex-col gap-gutter-xs">
            <h1 id="browse-heading" data-design-text-token="headline-lg" class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary text-balance">Browse events</h1>
            <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant max-w-prose">Reserve a booth with protected USDC escrow and verified organiser cancellation bonds.</p>
          </div>
          <span id="results-count" data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant tabular-nums shrink-0">{{ loading ? 'Loading...' : 'Showing ' + filtered.length + (filtered.length === 1 ? ' upcoming market' : ' upcoming markets') }}</span>
        </div>

        <!-- Search & Filter Controls -->
        <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-md md:p-gutter-lg shadow-[0_4px_16px_-4px_rgba(0,17,42,0.04)] flex flex-col gap-gutter-md">
          <!-- Search Input -->
          <div class="relative">
            <label for="event-search" class="sr-only">Search events</label>
            <span class="material-symbols-outlined text-title-lg text-light-on-surface-variant absolute left-3.5 top-1/2 -translate-y-1/2 pointer-events-none" aria-hidden="true">search</span>
            <input id="event-search" type="search" v-model="q" placeholder="Search by market name, city, or category..." class="w-full pl-11 pr-4 py-3 rounded bg-light-surface-container-low border border-light-outline-variant/70 font-body text-body-md text-light-primary placeholder:text-light-on-surface-variant focus:border-light-primary focus:ring-1 focus:ring-light-primary focus:bg-light-surface-container-lowest transition-colors duration-state-change">
          </div>

          <!-- Filter Chips Row -->
          <div class="flex flex-wrap items-center gap-gutter-sm">
            <!-- Category Filter -->
            <div class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-light-surface-container-low border border-light-outline-variant/70">
              <span class="material-symbols-outlined text-body-md text-light-on-surface-variant" aria-hidden="true">category</span>
              <label for="filter-category" class="sr-only">Category</label>
              <select id="filter-category" v-model="fCat" class="bg-transparent border-0 p-0 pr-5 font-label text-label-md text-light-primary focus:ring-0 cursor-pointer"><option value="all">All categories</option><option v-for="c in categories" :key="c" :value="c">{{ c }}</option></select>
            </div>

            <!-- Date Filter -->
            <div class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-light-surface-container-low border border-light-outline-variant/70">
              <span class="material-symbols-outlined text-body-md text-light-on-surface-variant" aria-hidden="true">calendar_today</span>
              <label for="filter-date" class="sr-only">Date</label>
              <select id="filter-date" v-model="fDate" class="bg-transparent border-0 p-0 pr-5 font-label text-label-md text-light-primary focus:ring-0 cursor-pointer"><option value="all">Any date</option><option value="week">Next 7 days</option><option value="month">Next 30 days</option></select>
            </div>

            <!-- Price Range Filter -->
            <div class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-light-surface-container-low border border-light-outline-variant/70">
              <span class="material-symbols-outlined text-body-md text-light-on-surface-variant" aria-hidden="true">payments</span>
              <label for="filter-price" class="sr-only">Price range</label>
              <select id="filter-price" v-model="fPrice" class="bg-transparent border-0 p-0 pr-5 font-label text-label-md text-light-primary focus:ring-0 cursor-pointer"><option value="all">Any price</option><option value="under50">Under 50.00 USDC</option><option value="50plus">50.00+ USDC</option></select>
            </div>

            <!-- COMPONENT: chip-with-icon (Trusted organisers only) -->
            <button id="trusted-only-chip" data-component-id="chip-with-icon" data-component-type="chip" data-component-variant="filter" type="button" :aria-pressed="trustedOnly" @click="trustedOnly = !trustedOnly" :class="trustedOnly ? 'bg-light-surface-container ring-1 ring-light-primary' : ''" class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-light-surface-container-lowest border border-light-outline-variant text-light-primary font-label text-label-md hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
              <span id="trusted-chip-icon" class="material-symbols-outlined text-body-md text-status-released-text" aria-hidden="true">verified_user</span>
              <span data-design-text-token="label-md">Trusted organisers only</span>
            </button>
          </div>
        </div>
      </section>

      <!-- Event Cards Grid -->
      <section aria-label="Upcoming events">
        <p v-if="loading" class="py-16 text-center font-body text-body-md text-light-on-surface-variant">Loading events from Stellar...</p>
        <div v-else-if="loadError" class="bg-light-error-container text-light-on-error-container rounded-lg p-gutter-lg font-body text-body-md">{{ loadError }}</div>
        <div v-else-if="filtered.length" id="events-grid" class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-gutter-lg items-stretch">
          <article v-for="e in filtered" :key="e.id" class="event-card bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg overflow-hidden shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col justify-between h-full">
            <div>
              <div class="relative h-48 bg-light-surface-container">
                <img :src="e.image" :alt="e.title" class="w-full h-48 object-cover">
                <div v-if="e.soldOut" class="absolute inset-0 bg-light-primary/55 flex items-center justify-center">
                  <span class="px-4 py-1.5 rounded-full bg-light-surface-container-lowest text-light-primary font-label text-label-lg shadow-sm">Sold out</span>
                </div>
              </div>
              <div class="p-gutter-lg flex flex-col gap-gutter-md">
                <div class="flex items-start justify-between gap-gutter-sm">
                  <div class="flex flex-col gap-1">
                    <h2 class="font-headline text-title-lg text-light-primary text-balance">{{ e.title }}</h2>
                    <p class="font-body text-body-sm text-light-on-surface-variant">{{ e.dateShort }} · {{ e.location || 'Location to be announced' }}</p>
                  </div>
                  <span class="font-label text-label-lg text-light-primary tabular-nums shrink-0">{{ money(e.price) }}</span>
                </div>
                <div class="flex flex-col gap-1.5">
                  <div class="flex items-center justify-between gap-gutter-sm">
                    <span class="font-label text-label-md text-light-primary tabular-nums">{{ e.soldOut ? 'All booths taken' : e.left + ' of ' + e.capacity + ' booths left' }}</span>
                    <span class="font-label text-label-sm text-light-on-surface-variant tabular-nums">{{ e.pct }}% booked</span>
                  </div>
                  <div class="w-full h-2 rounded-full bg-light-surface-container-high overflow-hidden" role="progressbar" :aria-valuenow="e.pct" aria-valuemin="0" aria-valuemax="100" aria-label="Booth availability">
                    <div class="h-full rounded-full bg-accent" :style="{ width: e.pct + '%' }"></div>
                  </div>
                </div>
                <div class="pt-gutter-sm border-t border-light-outline-variant/40 flex flex-col gap-1.5">
                  <div class="flex flex-wrap items-center justify-between gap-gutter-xs">
                    <span class="inline-flex items-center gap-1 font-label text-label-md" :class="e.tier.cls">
                      <span class="material-symbols-outlined text-title-md" style="font-variation-settings: 'FILL' 1;" aria-hidden="true">{{ e.tier.icon }}</span>
                      <span>{{ e.tier.label }}</span>
                    </span>
                    <span class="font-label text-label-md text-light-primary tabular-nums">Bond: {{ money(e.bond) }}</span>
                  </div>
                  <span class="font-label text-label-sm text-light-on-surface-variant">{{ e.stats.completed }} completed · {{ e.stats.cancelled }} cancelled · {{ e.stats.lostDisputes }} disputes</span>
                </div>
              </div>
            </div>
            <footer class="px-gutter-lg pb-gutter-lg">
              <router-link v-if="e.organiser === wallet.address" to="/organiser" class="w-full inline-flex items-center justify-center px-gutter-md py-2.5 rounded bg-light-primary text-light-on-primary font-label text-label-lg hover:bg-light-primary-container transition-colors duration-state-change cursor-pointer">Manage event</router-link>
              <router-link v-else-if="!e.soldOut" :to="'/events/' + e.id" class="w-full inline-flex items-center justify-center px-gutter-md py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">Select booth</router-link>
              <router-link v-else to="/marketplace" class="w-full inline-flex items-center justify-center px-gutter-md py-2.5 rounded bg-light-surface-container-low border border-light-outline-variant text-light-primary font-label text-label-lg hover:bg-light-surface-container transition-colors duration-state-change cursor-pointer">See resale booths</router-link>
            </footer>
          </article>
        </div>
        <div v-else class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-xl text-center flex flex-col items-center gap-gutter-md">
          <span class="material-symbols-outlined text-headline-lg text-light-on-surface-variant" aria-hidden="true">event_busy</span>
          <div class="flex flex-col gap-1">
            <h2 class="font-headline text-title-lg text-light-primary">{{ events.length ? 'No matching events found' : 'No events yet' }}</h2>
            <p class="font-body text-body-md text-light-on-surface-variant">{{ events.length ? 'Try clearing a filter or searching for another city or market type.' : 'Be the first to host an event and stake a bond.' }}</p>
          </div>
          <button v-if="events.length" type="button" @click="reset" class="px-gutter-md py-2 rounded bg-light-surface-container-low border border-light-outline-variant font-label text-label-lg text-light-primary hover:bg-light-surface-container cursor-pointer">Reset filters</button>
          <router-link v-else to="/organiser/new" class="px-gutter-md py-2 rounded bg-accent text-on-accent font-label text-label-lg cursor-pointer">Host an event</router-link>
        </div>
      </section>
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
</template>

<script setup>
import { ref, computed, onMounted } from 'vue'
import AppHeader from '../components/AppHeader.vue'
import { wallet } from '../wallet'
import { loadEvents, CATEGORIES } from '../events'
import { money, explainError } from '../chainutil'

const categories = CATEGORIES
const events = ref([])
const loading = ref(true)
const loadError = ref('')
const q = ref(''); const fCat = ref('all'); const fDate = ref('all'); const fPrice = ref('all'); const trustedOnly = ref(false)

onMounted(async () => {
  try { events.value = await loadEvents() } catch (e) { loadError.value = explainError(e) } finally { loading.value = false }
})

const filtered = computed(() => {
  const now = Date.now() / 1000
  const term = q.value.trim().toLowerCase()
  return events.value
    .filter((e) => !e.cancelled && e.eventTime > now)
    .filter((e) => !term || `${e.title} ${e.location} ${e.category}`.toLowerCase().includes(term))
    .filter((e) => fCat.value === 'all' || e.category === fCat.value)
    .filter((e) => fDate.value === 'all' || e.eventTime - now <= (fDate.value === 'week' ? 7 : 30) * 86400)
    .filter((e) => { const p = Number(e.price) / 1e7; return fPrice.value === 'all' || (fPrice.value === 'under50' ? p < 50 : p >= 50) })
    .filter((e) => !trustedOnly.value || ['Verified', 'Trusted'].includes(e.tier.label))
    .sort((a, b) => a.eventTime - b.eventTime)
})
function reset() { q.value = ''; fCat.value = 'all'; fDate.value = 'all'; fPrice.value = 'all'; trustedOnly.value = false }
</script>
