<!-- Ported from Stitch: boothvault_list_booth_for_resale_modal -->
<template>
<div class="min-h-screen flex flex-col">

    <!-- Top Navigation Bar (Shared App Shell) -->
    <AppHeader />

    <main id="top" class="flex-1 max-w-7xl w-full mx-auto px-5 md:px-page-x py-section-sm md:py-12 flex flex-col gap-gutter-xl">
      <div class="flex flex-col gap-gutter-xs">
        <h1 data-design-text-token="headline-lg" class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary">Resale marketplace</h1>
        <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant">Claim confirmed booth reservations from vendors who can no longer attend.</p>
      </div>
    </main>

    <!-- List Your Booking Modal (Open State) -->
    <div id="list-modal" role="dialog" aria-modal="true" aria-labelledby="list-modal-title" class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-light-scrim/55">
      <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg max-w-md w-full p-gutter-xl shadow-[0_24px_48px_-12px_rgba(0,17,42,0.22)] flex flex-col gap-gutter-lg">

        <div class="flex items-start justify-between gap-gutter-md">
          <div class="flex flex-col gap-1">
            <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant uppercase tracking-wider">Resale listing</span>
            <h2 id="list-modal-title" data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary">List your booking</h2>
          </div>
          <button type="button" aria-label="Close modal" class="inline-flex items-center justify-center w-9 h-9 rounded-full bg-light-surface-container-low text-light-on-surface-variant hover:bg-light-surface-container cursor-pointer">
            <span class="material-symbols-outlined text-title-lg" aria-hidden="true">close</span>
          </button>
        </div>

        <!-- Selected Booking Summary -->
        <div class="rounded-md bg-light-surface-container-low p-gutter-md flex items-center justify-between gap-gutter-sm">
          <div class="flex flex-col">
            <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Portland Sunday Makers</span>
            <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Oct 18, 2026 · Booth #12</span>
          </div>
          <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant tabular-nums shrink-0">Face: 10.00 USDC</span>
        </div>

        <!-- Price Input with Live Limit Hint -->
        <div class="flex flex-col gap-1.5">
          <div class="flex items-center justify-between gap-gutter-sm">
            <label for="resale-price-input" data-design-text-token="label-md" class="font-label text-label-md text-light-primary">Asking price (USDC)</label>
            <span data-design-text-token="label-sm" class="font-label text-label-sm text-accent tabular-nums">max 15.00 USDC</span>
          </div>
          <input id="resale-price-input" type="number" min="1" max="15" step="0.50" value="12.00" oninput="updatePayout()" class="w-full px-gutter-md py-2.5 rounded bg-light-surface-container-lowest border border-light-outline-variant font-mono text-mono-sm text-light-primary tabular-nums focus:border-light-primary focus:ring-1 focus:ring-light-primary">
          <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Resale prices are capped at 150% of the original booth fee.</span>
        </div>

        <!-- Payout Breakdown After 5% Royalty -->
        <div class="rounded-md bg-light-surface-container-low border border-light-outline-variant/50 p-gutter-md flex flex-col gap-gutter-sm">
          <div class="flex items-center justify-between gap-gutter-sm">
            <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Asking price</span>
            <span id="calc-ask" data-design-text-token="label-md" class="font-label text-label-md text-light-primary tabular-nums">12.00 USDC</span>
          </div>
          <div class="flex items-center justify-between gap-gutter-sm">
            <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Organiser royalty (5%)</span>
            <span id="calc-royalty" data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant tabular-nums">-0.60 USDC</span>
          </div>
          <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
            <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">You receive</span>
            <span id="calc-net" data-design-text-token="title-lg" class="font-headline text-title-lg text-status-released-text tabular-nums">11.40 USDC</span>
          </div>
        </div>

        <!-- Confirm / Cancel Buttons -->
        <div class="grid grid-cols-2 gap-gutter-md">
          <button type="button" class="inline-flex items-center justify-center px-gutter-md py-3 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low cursor-pointer">
            <span data-design-text-token="label-lg">Cancel</span>
          </button>
          <button type="button" class="inline-flex items-center justify-center px-gutter-md py-3 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary cursor-pointer">
            <span data-design-text-token="label-lg">Confirm listing</span>
          </button>
        </div>

      </div>
    </div>

  </div>
</template>

<script setup>
import AppHeader from '../components/AppHeader.vue'
</script>
