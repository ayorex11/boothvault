<!-- Ported from Stitch: boothvault_wallet_confirmation_modal -->
<template>
<div class="min-h-screen flex flex-col">

    <!-- Top Navigation Bar (Shared App Shell) -->
    <AppHeader />

    <main id="top" class="flex-1 max-w-7xl w-full mx-auto px-5 md:px-page-x py-gutter-xl md:py-12 flex flex-col gap-gutter-lg">
      <div>
        <router-link to="/events" class="inline-flex items-center gap-1.5 font-label text-label-lg text-light-on-surface-variant">
          <span class="material-symbols-outlined text-title-md" aria-hidden="true">arrow_back</span>
          <span data-design-text-token="label-lg">Back to events</span>
        </router-link>
      </div>

      <div class="grid grid-cols-1 lg:grid-cols-12 gap-gutter-xl items-start">
        <div class="lg:col-span-7 flex flex-col gap-gutter-xl">
          <div class="rounded-lg overflow-hidden bg-light-surface-container border border-light-outline-variant/60 shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)]">
            <img src="/images/event-1.webp" alt="Portland Sunday Makers Market sunlit outdoor canopy booths" class="w-full h-64 sm:h-80 md:h-96 object-cover">
          </div>
          <section class="flex flex-col gap-gutter-md">
            <h1 data-design-text-token="headline-lg" class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary text-balance">Portland Sunday Makers Market</h1>
            <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant max-w-prose">Sunday, Oct 18, 2026 · Hawthorne Blvd &amp; SE 37th Ave, Portland, OR</p>
          </section>
        </div>

        <aside class="lg:col-span-5 flex flex-col gap-gutter-md">
          <article class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_12px_32px_-8px_rgba(0,17,42,0.08)] flex flex-col gap-gutter-lg">
            <div class="flex flex-col">
              <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Booth reservation fee</span>
              <span data-design-text-token="headline-lg" class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary tabular-nums">10.00 USDC</span>
            </div>
            <button type="button" class="w-full inline-flex items-center justify-center px-gutter-lg py-3.5 rounded bg-accent text-on-accent font-label text-label-lg">
              <span data-design-text-token="label-lg">Reserve booth and deposit 10 USDC</span>
            </button>
          </article>
        </aside>
      </div>
    </main>

    <!-- Wallet Confirmation Modal (Open State) -->
    <div id="confirm-modal" role="dialog" aria-modal="true" aria-labelledby="modal-title" class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-light-scrim/55">
      <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg max-w-md w-full p-gutter-xl shadow-[0_24px_48px_-12px_rgba(0,17,42,0.22)] flex flex-col gap-gutter-lg">

        <div class="flex items-start justify-between gap-gutter-md">
          <div class="flex flex-col gap-1">
            <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant uppercase tracking-wider">Wallet confirmation</span>
            <h2 id="modal-title" data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary">Confirm booth deposit</h2>
          </div>
          <button type="button" aria-label="Close modal" class="inline-flex items-center justify-center w-9 h-9 rounded-full bg-light-surface-container-low text-light-on-surface-variant hover:bg-light-surface-container cursor-pointer">
            <span class="material-symbols-outlined text-title-lg" aria-hidden="true">close</span>
          </button>
        </div>

        <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant text-pretty">
          Review the transaction details below before approving the deposit from your connected Stellar wallet.
        </p>

        <!-- Transaction Breakdown -->
        <div class="rounded-md bg-light-surface-container-low border border-light-outline-variant/50 p-gutter-md flex flex-col gap-gutter-md">
          <div class="flex items-center justify-between gap-gutter-sm">
            <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Amount</span>
            <span data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">10.00 USDC</span>
          </div>

          <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
            <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Destination</span>
            <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary text-right">BoothVault escrow contract</span>
          </div>

          <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
            <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Contract address</span>
            <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">CBV7...K9M2</span>
          </div>

          <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
            <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Network fee</span>
            <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">0.00001 XLM</span>
          </div>
        </div>

        <!-- Confirm / Cancel Actions -->
        <div class="grid grid-cols-2 gap-gutter-md">
          <!-- COMPONENT: button-secondary -->
          <button data-component-id="button-secondary" data-component-type="button" data-component-variant="secondary" type="button" class="inline-flex items-center justify-center px-gutter-md py-3 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
            <span data-design-text-token="label-lg">Cancel</span>
          </button>

          <!-- COMPONENT: button-primary -->
          <button data-component-id="button-primary" data-component-type="button" data-component-variant="primary" type="button" class="inline-flex items-center justify-center px-gutter-md py-3 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
            <span data-design-text-token="label-lg">Confirm</span>
          </button>
        </div>

      </div>
    </div>

  </div>
</template>

<script setup>
import AppHeader from '../components/AppHeader.vue'
</script>
