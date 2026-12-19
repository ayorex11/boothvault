<!-- Ported from Stitch: boothvault_cancel_event_confirmation -->
<template>
<div class="min-h-screen flex flex-col">

    <!-- Top Navigation Bar (Shared App Shell) -->
    <AppHeader />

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

<script setup>
import AppHeader from '../components/AppHeader.vue'
</script>
