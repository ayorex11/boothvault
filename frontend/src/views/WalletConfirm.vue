<!-- Ported from Stitch: boothvault_wallet_confirmation_modal -->
<template>
<div class="min-h-screen flex flex-col">

    <!-- Top Navigation Bar (Shared App Shell) -->
    <header class="sticky top-0 z-30 bg-light-surface-container-lowest border-b border-light-outline-variant/60">
      <div class="max-w-7xl mx-auto px-5 md:px-page-x h-20 flex items-center justify-between gap-gutter-md">

        <!-- Brand Mark -->
        <router-link to="/" class="inline-flex items-center gap-2.5 shrink-0 rounded-sm">
          <svg width="32" height="32" viewBox="0 0 32 32" fill="none" aria-hidden="true">
            <rect width="32" height="32" rx="8" fill="#00112A"></rect>
            <path d="M8 12.5C8 11.1193 9.11929 10 10.5 10H21.5C22.8807 10 24 11.1193 24 12.5V21.5C24 22.8807 22.8807 24 21.5 24H10.5C9.11929 24 8 22.8807 8 21.5V12.5Z" stroke="#FFFFFF" stroke-width="2"></path>
            <path d="M12 10V8.5C12 7.67157 12.6716 7 13.5 7H18.5C19.3284 7 20 7.67157 20 8.5V10" stroke="#C94227" stroke-width="2" stroke-linecap="round"></path>
            <circle cx="16" cy="17" r="2.25" fill="#C94227"></circle>
          </svg>
          <span data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">BoothVault</span>
        </router-link>

        <!-- Desktop Navigation Links -->
        <nav aria-label="Primary navigation" class="hidden lg:flex items-center gap-gutter-lg">
          <router-link to="/events" aria-current="page" data-design-text-token="label-lg" class="font-label text-label-lg text-accent border-b-2 border-accent pb-1">Events</router-link>
          <router-link to="/marketplace" data-design-text-token="label-lg" class="font-label text-label-lg text-light-on-surface-variant">Marketplace</router-link>
          <router-link to="/bookings" data-design-text-token="label-lg" class="font-label text-label-lg text-light-on-surface-variant">My Bookings</router-link>
          <router-link to="/organiser" data-design-text-token="label-lg" class="font-label text-label-lg text-light-on-surface-variant">Organiser</router-link>
        </nav>

        <!-- Right Controls -->
        <div class="flex items-center gap-gutter-sm md:gap-gutter-md">
          <div role="group" aria-label="Switch role" class="hidden sm:inline-flex items-center p-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/60">
            <button type="button" aria-pressed="true" class="px-3 py-1 rounded-full font-label text-label-md bg-light-surface-container-lowest text-light-primary shadow-sm">
              <span data-design-text-token="label-md">Vendor</span>
            </button>
            <button type="button" aria-pressed="false" class="px-3 py-1 rounded-full font-label text-label-md text-light-on-surface-variant">
              <span data-design-text-token="label-md">Organiser</span>
            </button>
          </div>

          <button data-component-id="button-with-icon" data-component-type="button" data-component-variant="with-icon" type="button" class="inline-flex items-center justify-center gap-1.5 sm:gap-gutter-sm px-3 sm:px-gutter-md py-2 sm:py-2.5 rounded bg-light-surface-container-low text-light-primary border border-light-outline-variant font-label text-label-lg shrink-0">
            <span class="material-symbols-outlined text-title-md hidden sm:inline-block text-status-released-text" aria-hidden="true">verified</span>
            <span data-design-text-token="mono-sm" class="font-mono text-mono-sm tabular-nums">G7F2...QS4</span>
          </button>

          <button data-component-id="button-icon" data-component-type="button" data-component-variant="icon" type="button" aria-label="Toggle navigation menu" class="lg:hidden inline-flex items-center justify-center w-10 h-10 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant">
            <span class="material-symbols-outlined text-title-lg" aria-hidden="true">menu</span>
          </button>
        </div>
      </div>
    </header>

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
