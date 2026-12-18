<!-- Ported from Stitch: boothvault_cancel_event_confirmation -->
<template>
<div class="min-h-screen flex flex-col">

    <!-- Top Navigation Bar (Shared App Shell) -->
    <header class="sticky top-0 z-30 bg-light-surface-container-lowest border-b border-light-outline-variant/60">
      <div class="max-w-7xl mx-auto px-5 md:px-page-x h-20 flex items-center justify-between gap-gutter-md">
        <router-link to="/" class="inline-flex items-center gap-2.5 shrink-0">
          <svg width="32" height="32" viewBox="0 0 32 32" fill="none" aria-hidden="true">
            <rect width="32" height="32" rx="8" fill="#00112A"></rect>
            <path d="M8 12.5C8 11.1193 9.11929 10 10.5 10H21.5C22.8807 10 24 11.1193 24 12.5V21.5C24 22.8807 22.8807 24 21.5 24H10.5C9.11929 24 8 22.8807 8 21.5V12.5Z" stroke="#FFFFFF" stroke-width="2"></path>
            <path d="M12 10V8.5C12 7.67157 12.6716 7 13.5 7H18.5C19.3284 7 20 7.67157 20 8.5V10" stroke="#C94227" stroke-width="2" stroke-linecap="round"></path>
            <circle cx="16" cy="17" r="2.25" fill="#C94227"></circle>
          </svg>
          <span data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">BoothVault</span>
        </router-link>

        <nav aria-label="Primary navigation" class="hidden lg:flex items-center gap-gutter-lg">
          <router-link to="/events" data-design-text-token="label-lg" class="font-label text-label-lg text-light-on-surface-variant">Events</router-link>
          <router-link to="/marketplace" data-design-text-token="label-lg" class="font-label text-label-lg text-light-on-surface-variant">Marketplace</router-link>
          <router-link to="/bookings" data-design-text-token="label-lg" class="font-label text-label-lg text-light-on-surface-variant">My Bookings</router-link>
          <router-link to="/organiser" aria-current="page" data-design-text-token="label-lg" class="font-label text-label-lg text-accent border-b-2 border-accent pb-1">Organiser</router-link>
        </nav>

        <div class="flex items-center gap-gutter-sm md:gap-gutter-md">
          <div role="group" aria-label="Switch role" class="hidden sm:inline-flex items-center p-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/60">
            <button type="button" aria-pressed="false" class="px-3 py-1 rounded-full font-label text-label-md text-light-on-surface-variant">
              <span data-design-text-token="label-md">Vendor</span>
            </button>
            <button type="button" aria-pressed="true" class="px-3 py-1 rounded-full font-label text-label-md bg-light-surface-container-lowest text-light-primary shadow-sm">
              <span data-design-text-token="label-md">Organiser</span>
            </button>
          </div>

          <button type="button" class="inline-flex items-center justify-center gap-1.5 sm:gap-gutter-sm px-3 sm:px-gutter-md py-2 sm:py-2.5 rounded bg-light-surface-container-low text-light-primary border border-light-outline-variant font-label text-label-lg shrink-0">
            <span class="material-symbols-outlined text-title-md hidden sm:inline-block text-status-released-text" aria-hidden="true">verified</span>
            <span data-design-text-token="mono-sm" class="font-mono text-mono-sm tabular-nums">G7F2...QS4</span>
          </button>
        </div>
      </div>
    </header>

    <!-- Background Dashboard Preview -->
    <main class="flex-1 max-w-7xl w-full mx-auto px-5 md:px-page-x py-section-sm md:py-12 flex flex-col gap-gutter-xl" aria-hidden="true">
      <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-gutter-md">
        <div class="flex flex-col gap-gutter-xs">
          <h1 data-design-text-token="headline-lg" class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary">Organiser dashboard</h1>
          <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant">Manage your market events, track vendor escrow balances, and release or reclaim your staked bonds.</p>
        </div>
      </div>
      <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-gutter-md">
        <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg h-32"></div>
        <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg h-32"></div>
        <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg h-32"></div>
        <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg h-32"></div>
      </div>
    </main>

  </div>

  <!-- Cancel Event Confirmation Dialog (Open State) -->
  <div role="dialog" aria-modal="true" aria-labelledby="cancel-modal-title" class="fixed inset-0 z-50 bg-light-scrim/60 flex items-center justify-center p-5">
    <div class="bg-light-surface-container-lowest border border-light-outline-variant/70 rounded-lg max-w-lg w-full p-gutter-lg md:p-gutter-xl shadow-[0_16px_40px_-8px_rgba(0,17,42,0.20)] flex flex-col gap-gutter-lg">

      <!-- Modal Header -->
      <div class="flex items-start justify-between gap-gutter-md">
        <div class="flex items-center gap-gutter-md">
          <div class="w-11 h-11 rounded-full bg-status-cancelled-bg text-status-cancelled-text flex items-center justify-center shrink-0">
            <span class="material-symbols-outlined text-title-lg" aria-hidden="true">warning</span>
          </div>
          <div class="flex flex-col gap-0.5">
            <h2 id="cancel-modal-title" data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Cancel Ballard Makers Market?</h2>
            <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Scheduled for Nov 22, 2026 · 8 booths booked</p>
          </div>
        </div>
        <button type="button" aria-label="Close dialog" class="w-9 h-9 rounded flex items-center justify-center text-light-on-surface-variant hover:bg-light-surface-container-low cursor-pointer">
          <span class="material-symbols-outlined text-title-lg" aria-hidden="true">close</span>
        </button>
      </div>

      <!-- Warning Banner -->
      <div class="rounded-md bg-status-cancelled-bg/60 border border-status-cancelled-text/25 p-gutter-md flex items-start gap-gutter-sm">
        <span class="material-symbols-outlined text-title-md text-status-cancelled-text shrink-0 mt-0.5" aria-hidden="true">info</span>
        <p data-design-text-token="body-md" class="font-body text-body-md text-status-cancelled-text">
          All booked vendors will be refunded in full, and your 250.00 USDC bond will be shared equally among them. This action cannot be undone.
        </p>
      </div>

      <!-- Payout Breakdown -->
      <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
        <div class="flex items-center justify-between gap-gutter-sm">
          <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Vendor escrow refunds (8 booths)</span>
          <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary tabular-nums">1,120.00 USDC</span>
        </div>
        <div class="flex items-center justify-between gap-gutter-sm">
          <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Staked bond shared with vendors</span>
          <span data-design-text-token="label-lg" class="font-label text-label-lg text-status-cancelled-text tabular-nums">250.00 USDC</span>
        </div>
        <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
          <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Bond compensation per booth</span>
          <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary tabular-nums">31.25 USDC</span>
        </div>
      </div>

      <!-- Actions -->
      <div class="flex flex-col-reverse sm:flex-row sm:items-center justify-end gap-gutter-sm">
        <button type="button" class="px-gutter-lg py-2.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
          <span data-design-text-token="label-lg">Keep event</span>
        </button>
        <button type="button" class="px-gutter-lg py-2.5 rounded bg-status-cancelled-text text-on-accent font-label text-label-lg hover:opacity-90 transition-opacity duration-state-change cursor-pointer">
          <span data-design-text-token="label-lg">Yes, cancel event &amp; refund</span>
        </button>
      </div>

    </div>
  </div>
</template>
