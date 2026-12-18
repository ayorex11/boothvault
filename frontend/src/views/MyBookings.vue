<!-- Ported from Stitch: boothvault_my_bookings -->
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
          <router-link to="/bookings" aria-current="page" data-design-text-token="label-lg" class="font-label text-label-lg text-accent border-b-2 border-accent pb-1 transition-colors duration-state-change">My Bookings</router-link>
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

          <!-- COMPONENT: button-with-icon (Connected Wallet) -->
          <button id="wallet-connect-btn" data-component-id="button-with-icon" data-component-type="button" data-component-variant="with-icon" type="button" onclick="toggleWallet()" class="inline-flex items-center justify-center gap-1.5 sm:gap-gutter-sm px-3 sm:px-gutter-md py-2 sm:py-2.5 rounded bg-light-surface-container-low text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container active:scale-[0.99] focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-light-primary transition-colors duration-state-change ease-state-change cursor-pointer shrink-0">
            <span id="wallet-icon" class="material-symbols-outlined text-title-md hidden sm:inline-block text-status-released-text" aria-hidden="true">verified</span>
            <span id="wallet-label" data-design-text-token="mono-sm" class="font-mono text-mono-sm tabular-nums">G7F2...QS4</span>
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
          <router-link to="/bookings" aria-current="page" data-design-text-token="label-lg" class="py-2 font-label text-label-lg text-accent">My Bookings</router-link>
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

    <main id="top" class="flex-1 max-w-7xl w-full mx-auto px-5 md:px-page-x py-section-sm md:py-12 flex flex-col gap-gutter-xl">

      <!-- Page Header -->
      <section aria-labelledby="bookings-heading" class="flex flex-col gap-gutter-lg">
        <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-gutter-md">
          <div class="flex flex-col gap-gutter-xs">
            <h1 id="bookings-heading" data-design-text-token="headline-lg" class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary text-balance">My bookings</h1>
            <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant max-w-prose">Track your booth deposits, escrow timelines, resale listings, and refunds in one place.</p>
          </div>
          <router-link to="/events" class="inline-flex items-center justify-center gap-gutter-sm px-gutter-lg py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change shrink-0">
            <span data-design-text-token="label-lg">Browse events</span>
          </router-link>
        </div>

        <!-- Summary Row of 3 Metric Cards -->
        <div class="grid grid-cols-1 sm:grid-cols-3 gap-gutter-md">
          <!-- Summary 1: Total in escrow -->
          <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg shadow-[0_4px_16px_-4px_rgba(0,17,42,0.04)] flex flex-col gap-gutter-xs">
            <div class="flex items-center justify-between gap-gutter-sm">
              <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Total in escrow</span>
              <span class="material-symbols-outlined text-title-lg text-status-held-text" aria-hidden="true">lock</span>
            </div>
            <span data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary tabular-nums">425.00 USDC</span>
            <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Across 3 active bookings</span>
          </div>

          <!-- Summary 2: Released to organisers -->
          <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg shadow-[0_4px_16px_-4px_rgba(0,17,42,0.04)] flex flex-col gap-gutter-xs">
            <div class="flex items-center justify-between gap-gutter-sm">
              <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Released to organisers</span>
              <span class="material-symbols-outlined text-title-lg text-status-released-text" aria-hidden="true">check_circle</span>
            </div>
            <span data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary tabular-nums">310.00 USDC</span>
            <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">1 completed market</span>
          </div>

          <!-- Summary 3: Refunded -->
          <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg shadow-[0_4px_16px_-4px_rgba(0,17,42,0.04)] flex flex-col gap-gutter-xs">
            <div class="flex items-center justify-between gap-gutter-sm">
              <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Refunded</span>
              <span class="material-symbols-outlined text-title-lg text-status-refunded-text" aria-hidden="true">replay</span>
            </div>
            <span data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary tabular-nums">240.00 USDC</span>
            <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Plus 40.00 USDC bond share</span>
          </div>
        </div>
      </section>

      <!-- Main Two-Column Content: Booking Cards (Left) + Recent Transactions (Right) -->
      <div class="grid grid-cols-1 lg:grid-cols-12 gap-gutter-xl items-start">

        <!-- Left Column: Booking Cards List -->
        <section aria-label="Booking list" class="lg:col-span-8 flex flex-col gap-gutter-lg">

          <!-- Booking 1: HELD -->
          <article data-component-id="card-booking" data-component-type="card" data-component-variant="action" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col gap-gutter-lg">
            <header class="flex flex-wrap items-start justify-between gap-gutter-md">
              <div class="flex flex-col gap-1">
                <div class="flex flex-wrap items-center gap-gutter-sm">
                  <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Portland Sunday Makers Market</h2>
                  <!-- COMPONENT: badge-status-held -->
                  <span data-component-id="badge-status-held" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-held-bg text-status-held-text font-label text-label-md">
                    <span class="w-1.5 h-1.5 rounded-full bg-status-held-text" aria-hidden="true"></span>
                    <span data-design-text-token="label-md">Held</span>
                  </span>
                </div>
                <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Oct 18, 2026 · Booth #12 (Corner 10×10ft)</p>
              </div>

              <div class="flex flex-col items-start sm:items-end gap-1.5">
                <span data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">185.00 USDC</span>
                <!-- COMPONENT: chip-stellar-verified -->
                <a href="#tx-1" data-component-id="chip-stellar-verified" data-component-type="chip" data-component-variant="assist" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/70 text-light-primary hover:bg-light-surface-container transition-colors duration-state-change">
                  <span class="material-symbols-outlined text-body-md text-status-released-text" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">check_circle</span>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-primary">Verified on Stellar</span>
                  <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">7a3f...91c2</span>
                  <span class="material-symbols-outlined text-body-sm text-light-on-surface-variant" aria-hidden="true">open_in_new</span>
                </a>
              </div>
            </header>

            <!-- Escrow Timeline: Booked -> Event day -> Dispute window -> Released -->
            <div class="rounded-md bg-light-surface-container-low p-gutter-md">
              <ol class="grid grid-cols-2 sm:grid-cols-4 gap-gutter-sm">
                <li class="flex items-center gap-2">
                  <span class="w-5 h-5 rounded-full bg-status-released-bg text-status-released-text flex items-center justify-center shrink-0">
                    <span class="material-symbols-outlined text-body-sm" aria-hidden="true">check</span>
                  </span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary">Booked</span>
                </li>
                <li class="flex items-center gap-2">
                  <span class="w-5 h-5 rounded-full bg-status-held-bg text-status-held-text flex items-center justify-center shrink-0">
                    <span class="w-2 h-2 rounded-full bg-status-held-text" aria-hidden="true"></span>
                  </span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary">Event day</span>
                </li>
                <li class="flex items-center gap-2">
                  <span class="w-5 h-5 rounded-full bg-light-surface-container-high text-light-on-surface-variant flex items-center justify-center shrink-0">
                    <span class="w-1.5 h-1.5 rounded-full bg-light-outline" aria-hidden="true"></span>
                  </span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Dispute window</span>
                </li>
                <li class="flex items-center gap-2">
                  <span class="w-5 h-5 rounded-full bg-light-surface-container-high text-light-on-surface-variant flex items-center justify-center shrink-0">
                    <span class="w-1.5 h-1.5 rounded-full bg-light-outline" aria-hidden="true"></span>
                  </span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Released</span>
                </li>
              </ol>
            </div>

            <footer class="pt-gutter-sm border-t border-light-outline-variant/40 flex flex-wrap items-center justify-end gap-gutter-sm">
              <button type="button" class="px-gutter-md py-2 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">List for resale</span>
              </button>
              <button type="button" class="px-gutter-md py-2 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Raise a dispute</span>
              </button>
            </footer>
          </article>

          <!-- Booking 2: DISPUTED -->
          <article data-component-id="card-booking" data-component-type="card" data-component-variant="action" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col gap-gutter-lg">
            <header class="flex flex-wrap items-start justify-between gap-gutter-md">
              <div class="flex flex-col gap-1">
                <div class="flex flex-wrap items-center gap-gutter-sm">
                  <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Fremont Vintage &amp; Vinyl</h2>
                  <!-- COMPONENT: badge-status-disputed -->
                  <span data-component-id="badge-status-disputed" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-disputed-bg text-status-disputed-text font-label text-label-md">
                    <span class="w-1.5 h-1.5 rounded-full bg-status-disputed-text" aria-hidden="true"></span>
                    <span data-design-text-token="label-md">Disputed</span>
                  </span>
                </div>
                <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Nov 7, 2026 · Booth #04 · Power hookup missing on arrival</p>
              </div>

              <div class="flex flex-col items-start sm:items-end gap-1.5">
                <span data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">95.00 USDC</span>
                <a href="#tx-2" data-component-id="chip-stellar-verified" data-component-type="chip" data-component-variant="assist" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/70 text-light-primary hover:bg-light-surface-container transition-colors duration-state-change">
                  <span class="material-symbols-outlined text-body-md text-status-released-text" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">check_circle</span>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-primary">Verified on Stellar</span>
                  <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">4c8e...20b1</span>
                  <span class="material-symbols-outlined text-body-sm text-light-on-surface-variant" aria-hidden="true">open_in_new</span>
                </a>
              </div>
            </header>

            <!-- Escrow Timeline -->
            <div class="rounded-md bg-light-surface-container-low p-gutter-md">
              <ol class="grid grid-cols-2 sm:grid-cols-4 gap-gutter-sm">
                <li class="flex items-center gap-2">
                  <span class="w-5 h-5 rounded-full bg-status-released-bg text-status-released-text flex items-center justify-center shrink-0">
                    <span class="material-symbols-outlined text-body-sm" aria-hidden="true">check</span>
                  </span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary">Booked</span>
                </li>
                <li class="flex items-center gap-2">
                  <span class="w-5 h-5 rounded-full bg-status-released-bg text-status-released-text flex items-center justify-center shrink-0">
                    <span class="material-symbols-outlined text-body-sm" aria-hidden="true">check</span>
                  </span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary">Event day</span>
                </li>
                <li class="flex items-center gap-2">
                  <span class="w-5 h-5 rounded-full bg-status-disputed-bg text-status-disputed-text flex items-center justify-center shrink-0">
                    <span class="w-2 h-2 rounded-full bg-status-disputed-text" aria-hidden="true"></span>
                  </span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-status-disputed-text">Dispute window</span>
                </li>
                <li class="flex items-center gap-2">
                  <span class="w-5 h-5 rounded-full bg-light-surface-container-high text-light-on-surface-variant flex items-center justify-center shrink-0">
                    <span class="w-1.5 h-1.5 rounded-full bg-light-outline" aria-hidden="true"></span>
                  </span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Released</span>
                </li>
              </ol>
            </div>

            <footer class="pt-gutter-sm border-t border-light-outline-variant/40 flex flex-wrap items-center justify-between gap-gutter-sm">
              <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Payout paused during review</span>
              <button type="button" class="px-gutter-md py-2 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">View dispute details</span>
              </button>
            </footer>
          </article>

          <!-- Booking 3: REFUNDED -->
          <article data-component-id="card-booking" data-component-type="card" data-component-variant="action" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col gap-gutter-lg">
            <header class="flex flex-wrap items-start justify-between gap-gutter-md">
              <div class="flex flex-col gap-1">
                <div class="flex flex-wrap items-center gap-gutter-sm">
                  <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Eastside Street Food Fair</h2>
                  <!-- COMPONENT: badge-status-refunded -->
                  <span data-component-id="badge-status-refunded" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-refunded-bg text-status-refunded-text font-label text-label-md">
                    <span class="w-1.5 h-1.5 rounded-full bg-status-refunded-text" aria-hidden="true"></span>
                    <span data-design-text-token="label-md">Refunded</span>
                  </span>
                </div>
                <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Oct 24, 2026 · Event cancelled · Includes 40.00 USDC bond share</p>
              </div>

              <div class="flex flex-col items-start sm:items-end gap-1.5">
                <span data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">240.00 USDC</span>
                <a href="#tx-3" data-component-id="chip-stellar-verified" data-component-type="chip" data-component-variant="assist" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/70 text-light-primary hover:bg-light-surface-container transition-colors duration-state-change">
                  <span class="material-symbols-outlined text-body-md text-status-released-text" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">check_circle</span>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-primary">Verified on Stellar</span>
                  <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">9b12...64d0</span>
                  <span class="material-symbols-outlined text-body-sm text-light-on-surface-variant" aria-hidden="true">open_in_new</span>
                </a>
              </div>
            </header>

            <!-- Escrow Timeline -->
            <div class="rounded-md bg-light-surface-container-low p-gutter-md">
              <ol class="grid grid-cols-2 sm:grid-cols-4 gap-gutter-sm">
                <li class="flex items-center gap-2">
                  <span class="w-5 h-5 rounded-full bg-status-released-bg text-status-released-text flex items-center justify-center shrink-0">
                    <span class="material-symbols-outlined text-body-sm" aria-hidden="true">check</span>
                  </span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary">Booked</span>
                </li>
                <li class="flex items-center gap-2">
                  <span class="w-5 h-5 rounded-full bg-status-cancelled-bg text-status-cancelled-text flex items-center justify-center shrink-0">
                    <span class="material-symbols-outlined text-body-sm" aria-hidden="true">close</span>
                  </span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Event day</span>
                </li>
                <li class="flex items-center gap-2">
                  <span class="w-5 h-5 rounded-full bg-light-surface-container-high text-light-on-surface-variant flex items-center justify-center shrink-0">
                    <span class="w-1.5 h-1.5 rounded-full bg-light-outline" aria-hidden="true"></span>
                  </span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Dispute window</span>
                </li>
                <li class="flex items-center gap-2">
                  <span class="w-5 h-5 rounded-full bg-status-refunded-bg text-status-refunded-text flex items-center justify-center shrink-0">
                    <span class="material-symbols-outlined text-body-sm" aria-hidden="true">replay</span>
                  </span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary">Refunded</span>
                </li>
              </ol>
            </div>

            <footer class="pt-gutter-sm border-t border-light-outline-variant/40 flex flex-wrap items-center justify-between gap-gutter-sm">
              <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">280.00 USDC ready to withdraw</span>
              <button type="button" class="px-gutter-md py-2 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Claim refund</span>
              </button>
            </footer>
          </article>

          <!-- Booking 4: LISTED FOR RESALE -->
          <article data-component-id="card-booking" data-component-type="card" data-component-variant="action" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col gap-gutter-lg">
            <header class="flex flex-wrap items-start justify-between gap-gutter-md">
              <div class="flex flex-col gap-1">
                <div class="flex flex-wrap items-center gap-gutter-sm">
                  <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Ballard Ceramics Pop-Up</h2>
                  <!-- COMPONENT: badge-status-resale -->
                  <span data-component-id="badge-status-resale" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-resale-bg text-status-resale-text font-label text-label-md">
                    <span class="w-1.5 h-1.5 rounded-full bg-status-resale-text" aria-hidden="true"></span>
                    <span data-design-text-token="label-md">Listed for resale</span>
                  </span>
                </div>
                <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Nov 1, 2026 · Booth #07 · Listed on Marketplace</p>
              </div>

              <div class="flex flex-col items-start sm:items-end gap-1.5">
                <span data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">145.00 USDC</span>
                <a href="#tx-4" data-component-id="chip-stellar-verified" data-component-type="chip" data-component-variant="assist" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/70 text-light-primary hover:bg-light-surface-container transition-colors duration-state-change">
                  <span class="material-symbols-outlined text-body-md text-status-released-text" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">check_circle</span>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-primary">Verified on Stellar</span>
                  <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">2f5a...88e3</span>
                  <span class="material-symbols-outlined text-body-sm text-light-on-surface-variant" aria-hidden="true">open_in_new</span>
                </a>
              </div>
            </header>

            <!-- Escrow Timeline -->
            <div class="rounded-md bg-light-surface-container-low p-gutter-md">
              <ol class="grid grid-cols-2 sm:grid-cols-4 gap-gutter-sm">
                <li class="flex items-center gap-2">
                  <span class="w-5 h-5 rounded-full bg-status-released-bg text-status-released-text flex items-center justify-center shrink-0">
                    <span class="material-symbols-outlined text-body-sm" aria-hidden="true">check</span>
                  </span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary">Booked</span>
                </li>
                <li class="flex items-center gap-2">
                  <span class="w-5 h-5 rounded-full bg-status-resale-bg text-status-resale-text flex items-center justify-center shrink-0">
                    <span class="w-2 h-2 rounded-full bg-status-resale-text" aria-hidden="true"></span>
                  </span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary">Event day</span>
                </li>
                <li class="flex items-center gap-2">
                  <span class="w-5 h-5 rounded-full bg-light-surface-container-high text-light-on-surface-variant flex items-center justify-center shrink-0">
                    <span class="w-1.5 h-1.5 rounded-full bg-light-outline" aria-hidden="true"></span>
                  </span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Dispute window</span>
                </li>
                <li class="flex items-center gap-2">
                  <span class="w-5 h-5 rounded-full bg-light-surface-container-high text-light-on-surface-variant flex items-center justify-center shrink-0">
                    <span class="w-1.5 h-1.5 rounded-full bg-light-outline" aria-hidden="true"></span>
                  </span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Released</span>
                </li>
              </ol>
            </div>

            <footer class="pt-gutter-sm border-t border-light-outline-variant/40 flex flex-wrap items-center justify-end gap-gutter-sm">
              <button type="button" class="px-gutter-md py-2 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Cancel listing</span>
              </button>
              <button type="button" class="px-gutter-md py-2 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Raise a dispute</span>
              </button>
            </footer>
          </article>

        </section>

        <!-- Right-Hand Panel: Recent Transactions -->
        <aside aria-labelledby="recent-tx-heading" class="lg:col-span-4 lg:sticky lg:top-28">
          <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col gap-gutter-md">
            <div class="flex items-center justify-between gap-gutter-sm">
              <h2 id="recent-tx-heading" data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Recent transactions</h2>
              <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant">Stellar Testnet</span>
            </div>

            <ul class="divide-y divide-light-outline-variant/40">
              <!-- Tx 1 -->
              <li class="py-gutter-md first:pt-0 flex items-start justify-between gap-gutter-sm">
                <div class="flex flex-col gap-1">
                  <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Escrow deposit</span>
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Portland Sunday Makers</span>
                  <a href="#tx-1" class="inline-flex items-center gap-1 font-mono text-mono-sm text-light-on-surface-variant hover:text-light-primary tabular-nums">
                    <span data-design-text-token="mono-sm">7a3f...91c2</span>
                    <span class="material-symbols-outlined text-body-sm" aria-hidden="true">open_in_new</span>
                  </a>
                </div>
                <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary tabular-nums shrink-0">-185.00 USDC</span>
              </li>

              <!-- Tx 2 -->
              <li class="py-gutter-md flex items-start justify-between gap-gutter-sm">
                <div class="flex flex-col gap-1">
                  <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Resale listing</span>
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Ballard Ceramics Pop-Up</span>
                  <a href="#tx-4" class="inline-flex items-center gap-1 font-mono text-mono-sm text-light-on-surface-variant hover:text-light-primary tabular-nums">
                    <span data-design-text-token="mono-sm">2f5a...88e3</span>
                    <span class="material-symbols-outlined text-body-sm" aria-hidden="true">open_in_new</span>
                  </a>
                </div>
                <span data-design-text-token="label-md" class="font-label text-label-md text-status-resale-text tabular-nums shrink-0">145.00 USDC</span>
              </li>

              <!-- Tx 3 -->
              <li class="py-gutter-md flex items-start justify-between gap-gutter-sm">
                <div class="flex flex-col gap-1">
                  <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Dispute opened</span>
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Fremont Vintage &amp; Vinyl</span>
                  <a href="#tx-2" class="inline-flex items-center gap-1 font-mono text-mono-sm text-light-on-surface-variant hover:text-light-primary tabular-nums">
                    <span data-design-text-token="mono-sm">4c8e...20b1</span>
                    <span class="material-symbols-outlined text-body-sm" aria-hidden="true">open_in_new</span>
                  </a>
                </div>
                <span data-design-text-token="label-md" class="font-label text-label-md text-status-disputed-text tabular-nums shrink-0">95.00 USDC</span>
              </li>

              <!-- Tx 4 -->
              <li class="py-gutter-md flex items-start justify-between gap-gutter-sm">
                <div class="flex flex-col gap-1">
                  <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Bond refund ready</span>
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Eastside Street Food</span>
                  <a href="#tx-3" class="inline-flex items-center gap-1 font-mono text-mono-sm text-light-on-surface-variant hover:text-light-primary tabular-nums">
                    <span data-design-text-token="mono-sm">9b12...64d0</span>
                    <span class="material-symbols-outlined text-body-sm" aria-hidden="true">open_in_new</span>
                  </a>
                </div>
                <span data-design-text-token="label-md" class="font-label text-label-md text-status-released-text tabular-nums shrink-0">+280.00 USDC</span>
              </li>

              <!-- Tx 5 -->
              <li class="py-gutter-md last:pb-0 flex items-start justify-between gap-gutter-sm">
                <div class="flex flex-col gap-1">
                  <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Escrow released</span>
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Silverlake Holiday Bazaar</span>
                  <a href="#tx-5" class="inline-flex items-center gap-1 font-mono text-mono-sm text-light-on-surface-variant hover:text-light-primary tabular-nums">
                    <span data-design-text-token="mono-sm">5d91...3a7f</span>
                    <span class="material-symbols-outlined text-body-sm" aria-hidden="true">open_in_new</span>
                  </a>
                </div>
                <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant tabular-nums shrink-0">310.00 USDC</span>
              </li>
            </ul>
          </div>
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
</template>
