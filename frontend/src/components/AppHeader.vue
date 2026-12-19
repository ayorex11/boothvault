<script setup>
import { ref, computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { wallet, shortAddress, connect, disconnect } from '../wallet'
import { ADMIN_ADDRESS } from '../config'

const route = useRoute()
const router = useRouter()
const menuOpen = ref(false)
const walletMenu = ref(false)

const baseLinks = [
  { to: '/events', label: 'Events' },
  { to: '/marketplace', label: 'Marketplace' },
  { to: '/bookings', label: 'My bookings' },
  { to: '/organiser', label: 'Organiser' },
]
const links = computed(() => (wallet.address === ADMIN_ADDRESS ? [...baseLinks, { to: '/admin', label: 'Admin' }] : baseLinks))
const isActive = (to) => route.path === to || route.path.startsWith(to + '/')

// The toggle shows where you are: Organiser pages, Vendor pages, or neither.
const activeRole = computed(() => {
  const p = route.path
  if (p.startsWith('/organiser')) return 'organiser'
  if (p.startsWith('/bookings') || p.startsWith('/marketplace')) return 'vendor'
  return null
})
function pickRole(role) {
  router.push(role === 'organiser' ? '/organiser' : '/bookings')
}
async function copyAddress() {
  try { await navigator.clipboard.writeText(wallet.address) } catch { /* clipboard blocked */ }
  walletMenu.value = false
}
async function signOut() {
  walletMenu.value = false
  await disconnect()
}
</script>

<template>
  <header class="sticky top-0 z-30 bg-light-surface-container-lowest border-b border-light-outline-variant/60">
    <div class="max-w-7xl mx-auto px-5 md:px-page-x h-20 flex items-center justify-between gap-gutter-md">
      <router-link to="/" class="inline-flex items-center gap-2.5 shrink-0 rounded-sm focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-light-primary">
        <svg width="32" height="32" viewBox="0 0 32 32" fill="none" aria-hidden="true">
          <rect width="32" height="32" rx="8" fill="#00112A"></rect>
          <path d="M8 12.5C8 11.1193 9.11929 10 10.5 10H21.5C22.8807 10 24 11.1193 24 12.5V21.5C24 22.8807 22.8807 24 21.5 24H10.5C9.11929 24 8 22.8807 8 21.5V12.5Z" stroke="#FFFFFF" stroke-width="2"></path>
          <path d="M12 10V8.5C12 7.67157 12.6716 7 13.5 7H18.5C19.3284 7 20 7.67157 20 8.5V10" stroke="#C94227" stroke-width="2" stroke-linecap="round"></path>
          <circle cx="16" cy="17" r="2.25" fill="#C94227"></circle>
        </svg>
        <span class="font-headline text-title-lg text-light-primary">BoothVault</span>
      </router-link>

      <nav aria-label="Primary navigation" class="hidden lg:flex items-center gap-gutter-lg">
        <router-link
          v-for="l in links" :key="l.to" :to="l.to"
          class="font-label text-label-lg transition-colors duration-state-change"
          :class="isActive(l.to) ? 'text-accent border-b-2 border-accent pb-1' : 'text-light-on-surface-variant hover:text-light-primary'"
        >{{ l.label }}</router-link>
      </nav>

      <div class="flex items-center gap-gutter-sm md:gap-gutter-md">
        <div role="group" aria-label="Switch role" class="hidden sm:inline-flex items-center p-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/60">
          <button
            v-for="r in ['vendor', 'organiser']" :key="r" type="button"
            :aria-pressed="activeRole === r" @click="pickRole(r)"
            class="px-3 py-1 rounded-full font-label text-label-md capitalize transition-colors duration-state-change cursor-pointer"
            :class="activeRole === r ? 'bg-light-surface-container-lowest text-light-primary shadow-sm' : 'text-light-on-surface-variant hover:text-light-primary'"
          >{{ r }}</button>
        </div>

        <div class="relative">
          <button
            v-if="!wallet.address" type="button" :disabled="wallet.connecting" @click="connect"
            class="inline-flex items-center justify-center gap-1.5 sm:gap-gutter-sm px-3 sm:px-gutter-md py-2 sm:py-2.5 rounded bg-light-primary text-light-on-primary font-label text-label-lg hover:bg-light-primary-container active:scale-[0.99] disabled:opacity-60 transition-colors duration-state-change cursor-pointer shrink-0"
          >
            <span class="material-symbols-outlined text-title-md hidden sm:inline-block" aria-hidden="true">account_balance_wallet</span>
            <span>{{ wallet.connecting ? 'Connecting...' : 'Connect wallet' }}</span>
          </button>
          <button
            v-else type="button" @click="walletMenu = !walletMenu"
            class="inline-flex items-center justify-center gap-1.5 sm:gap-gutter-sm px-3 sm:px-gutter-md py-2 sm:py-2.5 rounded bg-light-surface-container-low text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container transition-colors duration-state-change cursor-pointer shrink-0"
          >
            <span class="material-symbols-outlined text-title-md hidden sm:inline-block text-status-released-text" aria-hidden="true">verified</span>
            <span class="font-mono text-mono-sm tabular-nums">{{ shortAddress(wallet.address) }}</span>
          </button>
          <div v-if="walletMenu" class="absolute right-0 mt-2 w-56 rounded-lg border border-light-outline-variant/60 bg-light-surface-container-lowest p-2 shadow-[0_8px_24px_-4px_rgba(0,17,42,0.12)]">
            <p class="px-3 py-2 font-mono text-mono-sm break-all text-light-on-surface-variant">{{ wallet.address }}</p>
            <button type="button" @click="copyAddress" class="w-full text-left px-3 py-2 rounded font-label text-label-lg hover:bg-light-surface-container-low cursor-pointer">Copy address</button>
            <button type="button" @click="signOut" class="w-full text-left px-3 py-2 rounded font-label text-label-lg text-light-error hover:bg-light-surface-container-low cursor-pointer">Disconnect</button>
          </div>
        </div>

        <button
          type="button" aria-label="Toggle navigation menu" :aria-expanded="menuOpen" @click="menuOpen = !menuOpen"
          class="lg:hidden inline-flex items-center justify-center w-10 h-10 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant hover:bg-light-surface-container-low cursor-pointer"
        >
          <span class="material-symbols-outlined text-title-lg" aria-hidden="true">{{ menuOpen ? 'close' : 'menu' }}</span>
        </button>
      </div>
    </div>

    <div v-if="menuOpen" class="lg:hidden border-t border-light-outline-variant/60 bg-light-surface-container-lowest px-5 py-gutter-md">
      <nav aria-label="Mobile navigation" class="flex flex-col gap-gutter-sm">
        <router-link
          v-for="l in links" :key="l.to" :to="l.to" @click="menuOpen = false"
          class="py-2 font-label text-label-lg" :class="isActive(l.to) ? 'text-accent' : 'text-light-primary'"
        >{{ l.label }}</router-link>
      </nav>
    </div>

    <div v-if="wallet.error" role="alert" class="bg-light-error-container text-light-on-error-container px-5 py-2 text-center font-label text-label-lg">
      {{ wallet.error }}
      <button type="button" class="ml-3 underline cursor-pointer" @click="wallet.error = ''">Dismiss</button>
    </div>
  </header>
</template>
