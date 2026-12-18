<!-- Ported from Stitch: boothvault_landing_page -->
<template>
<div class="min-h-screen flex flex-col">

    <!-- Top Navigation Bar (Shared App Shell) -->
    <header class="sticky top-0 z-30 bg-light-surface-container-lowest border-b border-light-outline-variant/60">
      <div class="max-w-7xl mx-auto px-5 md:px-page-x h-20 flex items-center justify-between gap-gutter-md">

        <!-- Brand Mark -->
        <router-link to="/" class="inline-flex items-center gap-2.5 shrink-0 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-light-primary rounded-sm">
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
          <router-link to="/events" data-design-text-token="label-lg" class="font-label text-label-lg text-light-on-surface-variant hover:text-light-primary transition-colors duration-state-change">Events</router-link>
          <router-link to="/marketplace" data-design-text-token="label-lg" class="font-label text-label-lg text-light-on-surface-variant hover:text-light-primary transition-colors duration-state-change">Marketplace</router-link>
          <router-link to="/bookings" data-design-text-token="label-lg" class="font-label text-label-lg text-light-on-surface-variant hover:text-light-primary transition-colors duration-state-change">My Bookings</router-link>
          <router-link to="/organiser" data-design-text-token="label-lg" class="font-label text-label-lg text-light-on-surface-variant hover:text-light-primary transition-colors duration-state-change">Organiser</router-link>
        </nav>

        <!-- Right Controls: Role Switcher + Connect Wallet + Mobile Menu -->
        <div class="flex items-center gap-gutter-sm md:gap-gutter-md">
          <!-- Role Switcher (Vendor / Organiser) -->
          <div role="group" aria-label="Switch role" class="hidden sm:inline-flex items-center p-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/60">
            <button id="role-vendor-btn" type="button" aria-pressed="true" onclick="setRole(&#39;vendor&#39;)" class="px-3 py-1 rounded-full font-label text-label-md bg-light-surface-container-lowest text-light-primary shadow-sm transition-colors duration-state-change cursor-pointer">
              <span data-design-text-token="label-md">Vendor</span>
            </button>
            <button id="role-organiser-btn" type="button" aria-pressed="false" onclick="setRole(&#39;organiser&#39;)" class="px-3 py-1 rounded-full font-label text-label-md text-light-on-surface-variant hover:text-light-primary transition-colors duration-state-change cursor-pointer">
              <span data-design-text-token="label-md">Organiser</span>
            </button>
          </div>

          <!-- COMPONENT: button-with-icon (Connect Wallet) -->
          <button id="wallet-connect-btn" data-component-id="button-with-icon" data-component-type="button" data-component-variant="with-icon" type="button" onclick="toggleWallet()" class="inline-flex items-center justify-center gap-1.5 sm:gap-gutter-sm px-3 sm:px-gutter-md py-2 sm:py-2.5 rounded bg-light-primary text-light-on-primary font-label text-label-lg hover:bg-light-primary-container active:scale-[0.99] focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-light-primary transition-colors duration-state-change ease-state-change cursor-pointer shrink-0">
            <span id="wallet-icon" class="material-symbols-outlined text-title-md hidden sm:inline-block" aria-hidden="true">account_balance_wallet</span>
            <span id="wallet-label" data-design-text-token="label-lg">Connect wallet</span>
          </button>

          <!-- Mobile Menu Button -->
          <button id="mobile-menu-btn" data-component-id="button-icon" data-component-type="button" data-component-variant="icon" type="button" aria-label="Toggle navigation menu" aria-expanded="false" onclick="toggleMobileMenu()" class="lg:hidden inline-flex items-center justify-center w-10 h-10 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant hover:bg-light-surface-container-low focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-light-primary transition-colors duration-state-change cursor-pointer">
            <span id="mobile-menu-icon" class="material-symbols-outlined text-title-lg" aria-hidden="true">menu</span>
          </button>
        </div>
      </div>

      <!-- Mobile Navigation Drawer -->
      <div id="mobile-menu" hidden class="lg:hidden border-t border-light-outline-variant/60 bg-light-surface-container-lowest px-5 py-gutter-md">
        <nav aria-label="Mobile navigation" class="flex flex-col gap-gutter-sm mb-gutter-md">
          <router-link to="/events" data-design-text-token="label-lg" class="py-2 font-label text-label-lg text-light-primary">Events</router-link>
          <router-link to="/marketplace" data-design-text-token="label-lg" class="py-2 font-label text-label-lg text-light-primary">Marketplace</router-link>
          <router-link to="/bookings" data-design-text-token="label-lg" class="py-2 font-label text-label-lg text-light-primary">My Bookings</router-link>
          <router-link to="/organiser" data-design-text-token="label-lg" class="py-2 font-label text-label-lg text-light-primary">Organiser</router-link>
        </nav>
        <div class="pt-gutter-sm border-t border-light-outline-variant/40 flex items-center justify-between">
          <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Active role</span>
          <div role="group" aria-label="Switch role mobile" class="inline-flex items-center p-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/60">
            <button id="role-vendor-mobile-btn" type="button" onclick="setRole(&#39;vendor&#39;)" class="px-3 py-1 rounded-full font-label text-label-md bg-light-surface-container-lowest text-light-primary shadow-sm cursor-pointer">
              <span data-design-text-token="label-md">Vendor</span>
            </button>
            <button id="role-organiser-mobile-btn" type="button" onclick="setRole(&#39;organiser&#39;)" class="px-3 py-1 rounded-full font-label text-label-md text-light-on-surface-variant cursor-pointer">
              <span data-design-text-token="label-md">Organiser</span>
            </button>
          </div>
        </div>
      </div>
    </header>

    <main id="top" class="flex-1">

      <!-- Hero Section -->
      <section class="max-w-7xl mx-auto px-5 md:px-page-x pt-section-sm pb-section-sm md:pt-section-lg md:pb-section-lg">
        <div class="grid grid-cols-1 lg:grid-cols-12 gap-gutter-xl lg:gap-12 items-center">

          <!-- Hero Copy & Actions -->
          <div class="lg:col-span-7 flex flex-col items-start gap-gutter-lg">
            <!-- COMPONENT: typography-display -->
            <h1 data-component-id="typography-display" data-component-type="typography" data-component-variant="display" data-design-text-token="display-lg" class="font-headline text-display-lg-mobile md:text-display-lg text-light-primary text-balance">Book booths safely. Get paid safely.</h1>

            <!-- COMPONENT: typography-body -->
            <p data-component-id="typography-body" data-component-type="typography" data-component-variant="body" data-design-text-token="body-lg" class="font-body text-body-lg text-light-on-surface-variant max-w-prose text-pretty">BoothVault holds your booth fee in a protected escrow account until the market day wraps up. Vendors get automatic protection if an event is cancelled, and organisers get guaranteed payouts once the event takes place.</p>

            <div class="flex flex-wrap items-center gap-gutter-md pt-gutter-xs">
              <!-- COMPONENT: button-primary -->
              <button data-component-id="button-primary" data-component-type="button" data-component-variant="primary" type="button" class="inline-flex items-center justify-center gap-gutter-sm px-gutter-lg py-3.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary active:scale-[0.99] focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent transition-colors duration-state-change ease-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Browse events</span>
              </button>

              <!-- COMPONENT: button-secondary -->
              <button data-component-id="button-secondary" data-component-type="button" data-component-variant="secondary" type="button" class="inline-flex items-center justify-center gap-gutter-sm px-gutter-lg py-3.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low active:scale-[0.99] focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-light-primary transition-colors duration-state-change ease-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Host an event</span>
              </button>
            </div>
          </div>

          <!-- Hero Right: Grounded Escrow Preview Card -->
          <div class="lg:col-span-5">
            <!-- COMPONENT: card-escrow-preview -->
            <article data-component-id="card-escrow-preview" data-component-type="card" data-component-variant="elevated" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_12px_32px_-8px_rgba(0,17,42,0.08)] flex flex-col gap-gutter-lg">
              <header class="flex items-start justify-between gap-gutter-md">
                <div class="flex flex-col gap-gutter-xs">
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant uppercase tracking-wider">Escrow booking preview</span>
                  <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary text-balance">Portland Sunday Makers Market</h2>
                  <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant text-balance">Booth #12 · Corner 10×10ft · Oct 18, 2026</p>
                </div>
                <!-- COMPONENT: badge-status-held -->
                <span data-component-id="badge-status-held" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-held-bg text-status-held-text font-label text-label-md shrink-0">
                  <span class="w-1.5 h-1.5 rounded-full bg-status-held-text" aria-hidden="true"></span>
                  <span data-design-text-token="label-md">Held</span>
                </span>
              </header>

              <!-- Organiser Trust Badge -->
              <div class="flex flex-col gap-gutter-xs">
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Hosted by <strong class="font-semibold text-light-primary">Willamette Pop-Up Collective</strong></span>
                <!-- COMPONENT: badge-trust-verified -->
                <div data-component-id="badge-trust-verified" data-component-type="badge" data-component-variant="trust" class="inline-flex flex-wrap items-center gap-gutter-sm px-3 py-1.5 rounded-full bg-light-surface-container-low border border-light-outline-variant/60 self-start">
                  <span class="inline-flex items-center gap-1 text-status-released-text font-label text-label-md">
                    <span class="material-symbols-outlined text-title-md" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">verified_user</span>
                    <span data-design-text-token="label-md">Verified</span>
                  </span>
                  <span class="text-light-outline-variant" aria-hidden="true">·</span>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant tabular-nums">24 completed · 0 cancelled · 0 disputes</span>
                </div>
              </div>

              <!-- Protected Amounts -->
              <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-md">
                <div class="flex flex-wrap items-center justify-between gap-gutter-sm">
                  <div class="flex flex-col">
                    <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Vendor booth deposit</span>
                    <span data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">185.00 USDC</span>
                  </div>
                  <!-- COMPONENT: chip-stellar-verified -->
                  <a href="#stellar-tx" data-component-id="chip-stellar-verified" data-component-type="chip" data-component-variant="assist" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-light-surface-container-lowest border border-light-outline-variant/70 text-light-primary hover:bg-light-surface-container transition-colors duration-state-change">
                    <span class="material-symbols-outlined text-body-md text-status-released-text" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">check_circle</span>
                    <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-primary">Verified on Stellar</span>
                    <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">7a3f...91c2</span>
                    <span class="material-symbols-outlined text-body-sm text-light-on-surface-variant" aria-hidden="true">open_in_new</span>
                  </a>
                </div>

                <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Organiser cancellation bond staked</span>
                  <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary tabular-nums">500.00 USDC</span>
                </div>
              </div>
            </article>
          </div>

        </div>
      </section>

      <!-- 3-Step "How it works" Strip -->
      <section aria-labelledby="how-it-works-heading" class="bg-light-surface-container-low border-y border-light-outline-variant/50 py-section-sm md:py-section-lg">
        <div class="max-w-7xl mx-auto px-5 md:px-page-x">
          <div class="mb-gutter-xl">
            <h2 id="how-it-works-heading" data-design-text-token="headline-lg" class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary text-balance">How BoothVault works</h2>
            <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant mt-gutter-xs max-w-prose">Simple, transparent protection from the moment you reserve a stall to the end of market day.</p>
          </div>

          <div class="grid grid-cols-1 md:grid-cols-3 gap-gutter-lg items-stretch">
            <!-- Step 1 -->
            <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-xl shadow-[0_4px_16px_-4px_rgba(0,17,42,0.04)] flex flex-col gap-gutter-md h-full">
              <div class="w-11 h-11 rounded-md bg-accent-soft text-on-accent-soft flex items-center justify-center">
                <span class="material-symbols-outlined text-headline-md" aria-hidden="true">event_available</span>
              </div>
              <h3 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Book and deposit</h3>
              <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant text-pretty">Pick your booth spot and pay the fee in USDC. Your money is locked in a neutral escrow vault—never sent to a personal account.</p>
            </div>

            <!-- Step 2 -->
            <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-xl shadow-[0_4px_16px_-4px_rgba(0,17,42,0.04)] flex flex-col gap-gutter-md h-full">
              <div class="w-11 h-11 rounded-md bg-accent-soft text-on-accent-soft flex items-center justify-center">
                <span class="material-symbols-outlined text-headline-md" aria-hidden="true">storefront</span>
              </div>
              <h3 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Event happens</h3>
              <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant text-pretty">Show up, set up your table, and sell to shoppers. Every organiser also stakes a bond so you are covered if an event is called off.</p>
            </div>

            <!-- Step 3 -->
            <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-xl shadow-[0_4px_16px_-4px_rgba(0,17,42,0.04)] flex flex-col gap-gutter-md h-full">
              <div class="w-11 h-11 rounded-md bg-accent-soft text-on-accent-soft flex items-center justify-center">
                <span class="material-symbols-outlined text-headline-md" aria-hidden="true">payments</span>
              </div>
              <h3 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Money is released</h3>
              <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant text-pretty">Once the event concludes smoothly, booth fees are released to the organiser and their security bond is returned automatically.</p>
            </div>
          </div>
        </div>
      </section>

      <!-- Three Feature Cards -->
      <section aria-labelledby="features-heading" class="max-w-7xl mx-auto px-5 md:px-page-x py-section-sm md:py-section-lg">
        <div class="mb-gutter-xl">
          <h2 id="features-heading" data-design-text-token="headline-lg" class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary text-balance">Built for real-world markets</h2>
          <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant mt-gutter-xs max-w-prose">Clear guarantees for vendors and organisers, without any of the crypto complexity.</p>
        </div>

        <div class="grid grid-cols-1 md:grid-cols-3 gap-gutter-lg items-stretch">

          <!-- Feature 1: Organiser bonds -->
          <article data-component-id="card-elevated" data-component-type="card" data-component-variant="elevated" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col justify-between gap-gutter-lg h-full">
            <div class="flex flex-col gap-gutter-md">
              <div class="w-11 h-11 rounded-md bg-accent-soft text-on-accent-soft flex items-center justify-center">
                <span class="material-symbols-outlined text-headline-md" aria-hidden="true">shield_lock</span>
              </div>
              <h3 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Organiser bonds</h3>
              <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant text-pretty">Organisers stake a refundable bond before listing booths. If an event is cancelled, vendors receive their full booth fee plus bond compensation.</p>
            </div>
            <div class="pt-gutter-md border-t border-light-outline-variant/40 flex items-center justify-between gap-gutter-sm">
              <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">If cancelled</span>
              <!-- COMPONENT: badge-status-refunded -->
              <span data-component-id="badge-status-refunded" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-refunded-bg text-status-refunded-text font-label text-label-md">
                <span class="w-1.5 h-1.5 rounded-full bg-status-refunded-text" aria-hidden="true"></span>
                <span data-design-text-token="label-md">Refunded</span>
              </span>
            </div>
          </article>

          <!-- Feature 2: On-chain trust score -->
          <article data-component-id="card-elevated" data-component-type="card" data-component-variant="elevated" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col justify-between gap-gutter-lg h-full">
            <div class="flex flex-col gap-gutter-md">
              <div class="w-11 h-11 rounded-md bg-accent-soft text-on-accent-soft flex items-center justify-center">
                <span class="material-symbols-outlined text-headline-md" aria-hidden="true">verified_user</span>
              </div>
              <h3 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">On-chain trust score</h3>
              <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant text-pretty">Every organiser carries a transparent track record of completed events, cancellations, and disputes—verified directly on Stellar.</p>
            </div>
            <div class="pt-gutter-md border-t border-light-outline-variant/40 flex flex-wrap items-center gap-gutter-xs">
              <span class="inline-flex items-center gap-1 text-status-released-text font-label text-label-md">
                <span class="material-symbols-outlined text-title-md" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">verified_user</span>
                <span data-design-text-token="label-md">Trusted</span>
              </span>
              <span class="text-light-outline-variant" aria-hidden="true">·</span>
              <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant tabular-nums">12 completed · 0 cancelled · 0 disputes</span>
            </div>
          </article>

          <!-- Feature 3: Tradeable booth reservations -->
          <article data-component-id="card-elevated" data-component-type="card" data-component-variant="elevated" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col justify-between gap-gutter-lg h-full">
            <div class="flex flex-col gap-gutter-md">
              <div class="w-11 h-11 rounded-md bg-accent-soft text-on-accent-soft flex items-center justify-center">
                <span class="material-symbols-outlined text-headline-md" aria-hidden="true">swap_horiz</span>
              </div>
              <h3 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Tradeable booth reservations</h3>
              <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant text-pretty">Plans changed? List your confirmed booth on the Marketplace so another vendor can step in and take over your escrow safely.</p>
            </div>
            <div class="pt-gutter-md border-t border-light-outline-variant/40 flex items-center justify-between gap-gutter-sm">
              <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Resale status</span>
              <!-- COMPONENT: badge-status-resale -->
              <span data-component-id="badge-status-resale" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-resale-bg text-status-resale-text font-label text-label-md">
                <span class="w-1.5 h-1.5 rounded-full bg-status-resale-text" aria-hidden="true"></span>
                <span data-design-text-token="label-md">Listed for resale</span>
              </span>
            </div>
          </article>

        </div>
      </section>

    </main>

    <!-- Footer -->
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
