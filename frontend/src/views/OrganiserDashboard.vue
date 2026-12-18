<!-- Ported from Stitch: boothvault_organiser_dashboard -->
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
          <router-link to="/organiser" aria-current="page" data-design-text-token="label-lg" class="font-label text-label-lg text-accent border-b-2 border-accent pb-1 transition-colors duration-state-change">Organiser</router-link>
        </nav>

        <!-- Right Controls: Role Switcher + Connect Wallet + Mobile Menu -->
        <div class="flex items-center gap-gutter-sm md:gap-gutter-md">
          <!-- Role Switcher (Vendor / Organiser) -->
          <div role="group" aria-label="Switch role" class="hidden sm:inline-flex items-center p-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/60">
            <button id="role-vendor-btn" type="button" aria-pressed="false" onclick="setRole(&#39;vendor&#39;)" class="px-3 py-1 rounded-full font-label text-label-md text-light-on-surface-variant hover:text-light-primary transition-colors duration-state-change cursor-pointer">
              <span data-design-text-token="label-md">Vendor</span>
            </button>
            <button id="role-organiser-btn" type="button" aria-pressed="true" onclick="setRole(&#39;organiser&#39;)" class="px-3 py-1 rounded-full font-label text-label-md bg-light-surface-container-lowest text-light-primary shadow-sm transition-colors duration-state-change cursor-pointer">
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
          <router-link to="/bookings" data-design-text-token="label-lg" class="py-2 font-label text-label-lg text-light-primary">My Bookings</router-link>
          <router-link to="/organiser" aria-current="page" data-design-text-token="label-lg" class="py-2 font-label text-label-lg text-accent">Organiser</router-link>
        </nav>
        <div class="pt-gutter-sm border-t border-light-outline-variant/40 flex items-center justify-between">
          <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Active role</span>
          <div role="group" aria-label="Switch role mobile" class="inline-flex items-center p-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/60">
            <button id="role-vendor-mobile-btn" type="button" onclick="setRole(&#39;vendor&#39;)" class="px-3 py-1 rounded-full font-label text-label-md text-light-on-surface-variant cursor-pointer">
              <span data-design-text-token="label-md">Vendor</span>
            </button>
            <button id="role-organiser-mobile-btn" type="button" onclick="setRole(&#39;organiser&#39;)" class="px-3 py-1 rounded-full font-label text-label-md bg-light-surface-container-lowest text-light-primary shadow-sm cursor-pointer">
              <span data-design-text-token="label-md">Organiser</span>
            </button>
          </div>
        </div>
      </div>
    </header>

    <main id="top" class="flex-1 max-w-7xl w-full mx-auto px-5 md:px-page-x py-section-sm md:py-12 flex flex-col gap-gutter-xl">

      <!-- Page Header -->
      <section aria-labelledby="organiser-heading" class="flex flex-col gap-gutter-lg">
        <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-gutter-md">
          <div class="flex flex-col gap-gutter-xs">
            <h1 id="organiser-heading" data-design-text-token="headline-lg" class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary text-balance">Organiser dashboard</h1>
            <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant max-w-prose">Manage your market events, track vendor escrow balances, and release or reclaim your staked bonds.</p>
          </div>
          <button type="button" class="inline-flex items-center justify-center gap-gutter-sm px-gutter-lg py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change shrink-0 cursor-pointer">
            <span class="material-symbols-outlined text-title-md" aria-hidden="true">add</span>
            <span data-design-text-token="label-lg">Create event</span>
          </button>
        </div>

        <!-- 4 Summary Cards -->
        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-gutter-md">
          <!-- Card 1: Active events -->
          <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg shadow-[0_4px_16px_-4px_rgba(0,17,42,0.04)] flex flex-col gap-gutter-xs">
            <div class="flex items-center justify-between gap-gutter-sm">
              <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Active events</span>
              <span class="material-symbols-outlined text-title-lg text-light-primary" aria-hidden="true">event</span>
            </div>
            <span data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary tabular-nums">3</span>
            <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">2 upcoming · 1 ready to confirm</span>
          </div>

          <!-- Card 2: Vendor payments held in escrow -->
          <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg shadow-[0_4px_16px_-4px_rgba(0,17,42,0.04)] flex flex-col gap-gutter-xs">
            <div class="flex items-center justify-between gap-gutter-sm">
              <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Vendor payments held</span>
              <span class="material-symbols-outlined text-title-lg text-status-held-text" aria-hidden="true">lock</span>
            </div>
            <span data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary tabular-nums">2,840.00 USDC</span>
            <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Across 24 booked booths</span>
          </div>

          <!-- Card 3: Released funds -->
          <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg shadow-[0_4px_16px_-4px_rgba(0,17,42,0.04)] flex flex-col gap-gutter-xs">
            <div class="flex items-center justify-between gap-gutter-sm">
              <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Released funds</span>
              <span class="material-symbols-outlined text-title-lg text-status-released-text" aria-hidden="true">check_circle</span>
            </div>
            <span data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary tabular-nums">4,120.00 USDC</span>
            <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">From 18 completed markets</span>
          </div>

          <!-- Card 4: Bond staked -->
          <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg shadow-[0_4px_16px_-4px_rgba(0,17,42,0.04)] flex flex-col gap-gutter-xs">
            <div class="flex items-center justify-between gap-gutter-sm">
              <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Bond staked</span>
              <span class="material-symbols-outlined text-title-lg text-accent" aria-hidden="true">shield</span>
            </div>
            <span data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary tabular-nums">750.00 USDC</span>
            <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">250.00 USDC per active event</span>
          </div>
        </div>
      </section>

      <!-- Trust Score Panel -->
      <section aria-labelledby="trust-score-heading" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col lg:flex-row lg:items-center justify-between gap-gutter-lg">
        <div class="flex flex-col gap-gutter-sm">
          <div class="flex flex-wrap items-center gap-gutter-sm">
            <h2 id="trust-score-heading" data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Organiser trust score</h2>
            <!-- COMPONENT: badge-trust-trusted -->
            <span data-component-id="badge-trust-trusted" data-component-type="badge" data-component-variant="trust" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-released-bg text-status-released-text">
              <span class="material-symbols-outlined text-body-md" aria-hidden="true">shield</span>
              <span data-design-text-token="label-md" class="font-label text-label-md">Trusted</span>
            </span>
          </div>
          <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant max-w-2xl">
            Complete 2 more markets without cancellations or lost disputes to reach Verified tier and unlock lower bond requirements.
          </p>
        </div>

        <div class="grid grid-cols-3 gap-gutter-md sm:gap-gutter-xl shrink-0 pt-gutter-sm lg:pt-0 border-t lg:border-t-0 lg:border-l border-light-outline-variant/50 lg:pl-gutter-xl">
          <div class="flex flex-col gap-0.5">
            <span data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary tabular-nums">18</span>
            <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Completed</span>
          </div>
          <div class="flex flex-col gap-0.5">
            <span data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary tabular-nums">0</span>
            <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Cancellations</span>
          </div>
          <div class="flex flex-col gap-0.5">
            <span data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary tabular-nums">0</span>
            <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Disputes lost</span>
          </div>
        </div>
      </section>

      <!-- Organiser Events Table -->
      <section aria-labelledby="events-table-heading" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] overflow-hidden flex flex-col">
        <div class="p-gutter-lg md:p-gutter-xl border-b border-light-outline-variant/50 flex flex-col sm:flex-row sm:items-center justify-between gap-gutter-sm">
          <div class="flex flex-col gap-0.5">
            <h2 id="events-table-heading" data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary">Your events</h2>
            <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Confirm completion after an event ends to start the dispute window and unlock your bond.</p>
          </div>
          <a href="#tx-organiser" data-component-id="chip-stellar-verified" data-component-type="chip" data-component-variant="assist" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/70 text-light-primary hover:bg-light-surface-container transition-colors duration-state-change w-fit">
            <span class="material-symbols-outlined text-body-md text-status-released-text" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">check_circle</span>
            <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-primary">Verified on Stellar</span>
            <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">8a4c...91d2</span>
            <span class="material-symbols-outlined text-body-sm text-light-on-surface-variant" aria-hidden="true">open_in_new</span>
          </a>
        </div>

        <div class="overflow-x-auto">
          <table class="w-full text-left border-collapse">
            <thead>
              <tr class="bg-light-surface-container-low border-b border-light-outline-variant/60">
                <th scope="col" class="px-gutter-lg py-3.5"><span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Event</span></th>
                <th scope="col" class="px-gutter-md py-3.5"><span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Date</span></th>
                <th scope="col" class="px-gutter-md py-3.5"><span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Booths sold</span></th>
                <th scope="col" class="px-gutter-md py-3.5"><span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Escrow held</span></th>
                <th scope="col" class="px-gutter-md py-3.5"><span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Bond status</span></th>
                <th scope="col" class="px-gutter-md py-3.5"><span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Status</span></th>
                <th scope="col" class="px-gutter-lg py-3.5 text-right"><span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Actions</span></th>
              </tr>
            </thead>
            <tbody class="divide-y divide-light-outline-variant/40">

              <!-- Row 1: Ended, ready to confirm completion -->
              <tr class="hover:bg-light-surface-container-low/50 transition-colors duration-state-change">
                <td class="px-gutter-lg py-gutter-md">
                  <div class="flex flex-col gap-0.5">
                    <span data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Fremont Vintage &amp; Vinyl</span>
                    <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Fremont Sunday Lot</span>
                  </div>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface">Nov 7, 2026</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface tabular-nums">10 / 10</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary tabular-nums">950.00 USDC</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant tabular-nums">Staked (250.00 USDC)</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-component-id="badge-status-held" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-held-bg text-status-held-text font-label text-label-md">
                    <span class="w-1.5 h-1.5 rounded-full bg-status-held-text" aria-hidden="true"></span>
                    <span data-design-text-token="label-md">Held</span>
                  </span>
                </td>
                <td class="px-gutter-lg py-gutter-md whitespace-nowrap text-right">
                  <div class="inline-flex items-center justify-end gap-gutter-sm">
                    <button type="button" onclick="confirmEvent(this)" class="px-3 py-1.5 rounded bg-accent text-on-accent font-label text-label-md hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                      <span data-design-text-token="label-md">Confirm completion</span>
                    </button>
                    <button type="button" onclick="openCancelDialog(&#39;Fremont Vintage &amp; Vinyl&#39;, &#39;10 booths&#39;, &#39;950.00 USDC&#39;, &#39;250.00 USDC&#39;, &#39;25.00 USDC&#39;)" class="px-3 py-1.5 rounded bg-light-surface-container-lowest text-status-cancelled-text border border-light-outline-variant font-label text-label-md hover:bg-status-cancelled-bg/50 transition-colors duration-state-change cursor-pointer">
                      <span data-design-text-token="label-md">Cancel event</span>
                    </button>
                  </div>
                </td>
              </tr>

              <!-- Row 2: Upcoming, Confirm completion disabled -->
              <tr class="hover:bg-light-surface-container-low/50 transition-colors duration-state-change">
                <td class="px-gutter-lg py-gutter-md">
                  <div class="flex flex-col gap-0.5">
                    <span data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Ballard Makers Market</span>
                    <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Ballard Commons</span>
                  </div>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface">Nov 22, 2026</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface tabular-nums">8 / 12</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary tabular-nums">1,120.00 USDC</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant tabular-nums">Staked (250.00 USDC)</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-component-id="badge-status-held" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-held-bg text-status-held-text font-label text-label-md">
                    <span class="w-1.5 h-1.5 rounded-full bg-status-held-text" aria-hidden="true"></span>
                    <span data-design-text-token="label-md">Held</span>
                  </span>
                </td>
                <td class="px-gutter-lg py-gutter-md whitespace-nowrap text-right">
                  <div class="inline-flex items-center justify-end gap-gutter-sm">
                    <button type="button" disabled title="Enabled after event date (Nov 22, 2026)" class="px-3 py-1.5 rounded bg-light-surface-container text-light-on-surface-variant border border-light-outline-variant/60 font-label text-label-md opacity-60 cursor-not-allowed">
                      <span data-design-text-token="label-md">Confirm completion</span>
                    </button>
                    <button type="button" onclick="openCancelDialog(&#39;Ballard Makers Market&#39;, &#39;8 booths&#39;, &#39;1,120.00 USDC&#39;, &#39;250.00 USDC&#39;, &#39;31.25 USDC&#39;)" class="px-3 py-1.5 rounded bg-light-surface-container-lowest text-status-cancelled-text border border-light-outline-variant font-label text-label-md hover:bg-status-cancelled-bg/50 transition-colors duration-state-change cursor-pointer">
                      <span data-design-text-token="label-md">Cancel event</span>
                    </button>
                  </div>
                </td>
              </tr>

              <!-- Row 3: Upcoming, Confirm completion disabled -->
              <tr class="hover:bg-light-surface-container-low/50 transition-colors duration-state-change">
                <td class="px-gutter-lg py-gutter-md">
                  <div class="flex flex-col gap-0.5">
                    <span data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Capitol Hill Holiday Pop-Up</span>
                    <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Cal Anderson Pavilion</span>
                  </div>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface">Dec 6, 2026</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface tabular-nums">6 / 15</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary tabular-nums">770.00 USDC</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant tabular-nums">Staked (250.00 USDC)</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-component-id="badge-status-held" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-held-bg text-status-held-text font-label text-label-md">
                    <span class="w-1.5 h-1.5 rounded-full bg-status-held-text" aria-hidden="true"></span>
                    <span data-design-text-token="label-md">Held</span>
                  </span>
                </td>
                <td class="px-gutter-lg py-gutter-md whitespace-nowrap text-right">
                  <div class="inline-flex items-center justify-end gap-gutter-sm">
                    <button type="button" disabled title="Enabled after event date (Dec 6, 2026)" class="px-3 py-1.5 rounded bg-light-surface-container text-light-on-surface-variant border border-light-outline-variant/60 font-label text-label-md opacity-60 cursor-not-allowed">
                      <span data-design-text-token="label-md">Confirm completion</span>
                    </button>
                    <button type="button" onclick="openCancelDialog(&#39;Capitol Hill Holiday Pop-Up&#39;, &#39;6 booths&#39;, &#39;770.00 USDC&#39;, &#39;250.00 USDC&#39;, &#39;41.67 USDC&#39;)" class="px-3 py-1.5 rounded bg-light-surface-container-lowest text-status-cancelled-text border border-light-outline-variant font-label text-label-md hover:bg-status-cancelled-bg/50 transition-colors duration-state-change cursor-pointer">
                      <span data-design-text-token="label-md">Cancel event</span>
                    </button>
                  </div>
                </td>
              </tr>

              <!-- Row 4: Completed, Reclaim bond enabled -->
              <tr class="hover:bg-light-surface-container-low/50 transition-colors duration-state-change">
                <td class="px-gutter-lg py-gutter-md">
                  <div class="flex flex-col gap-0.5">
                    <span data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Green Lake Harvest Fair</span>
                    <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Green Lake Plaza</span>
                  </div>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface">Oct 18, 2026</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface tabular-nums">14 / 14</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-on-surface-variant tabular-nums">0.00 USDC</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-status-released-text tabular-nums">Ready (250.00 USDC)</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-component-id="badge-status-released" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-released-bg text-status-released-text font-label text-label-md">
                    <span class="w-1.5 h-1.5 rounded-full bg-status-released-text" aria-hidden="true"></span>
                    <span data-design-text-token="label-md">Released</span>
                  </span>
                </td>
                <td class="px-gutter-lg py-gutter-md whitespace-nowrap text-right">
                  <button type="button" onclick="reclaimBond(this)" class="px-3 py-1.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-md hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
                    <span data-design-text-token="label-md">Reclaim bond</span>
                  </button>
                </td>
              </tr>

              <!-- Row 5: Cancelled -->
              <tr class="hover:bg-light-surface-container-low/50 transition-colors duration-state-change">
                <td class="px-gutter-lg py-gutter-md">
                  <div class="flex flex-col gap-0.5">
                    <span data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Eastside Street Food Fair</span>
                    <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Bellevue Civic Plaza</span>
                  </div>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface">Oct 24, 2026</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface tabular-nums">8 / 10</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-on-surface-variant tabular-nums">0.00 USDC</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Shared with vendors</span>
                </td>
                <td class="px-gutter-md py-gutter-md whitespace-nowrap">
                  <span data-component-id="badge-status-cancelled" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-cancelled-bg text-status-cancelled-text font-label text-label-md">
                    <span class="w-1.5 h-1.5 rounded-full bg-status-cancelled-text" aria-hidden="true"></span>
                    <span data-design-text-token="label-md">Cancelled</span>
                  </span>
                </td>
                <td class="px-gutter-lg py-gutter-md whitespace-nowrap text-right">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Refunds settled</span>
                </td>
              </tr>

            </tbody>
          </table>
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

  <!-- Cancel Event Confirmation Dialog (Interactive) -->
  <div id="cancel-modal" hidden role="dialog" aria-modal="true" aria-labelledby="cancel-modal-title" class="fixed inset-0 z-50 bg-light-scrim/60 flex items-center justify-center p-5">
    <div class="bg-light-surface-container-lowest border border-light-outline-variant/70 rounded-lg max-w-lg w-full p-gutter-lg md:p-gutter-xl shadow-[0_16px_40px_-8px_rgba(0,17,42,0.20)] flex flex-col gap-gutter-lg">
      <div class="flex items-start justify-between gap-gutter-md">
        <div class="flex items-center gap-gutter-md">
          <div class="w-11 h-11 rounded-full bg-status-cancelled-bg text-status-cancelled-text flex items-center justify-center shrink-0">
            <span class="material-symbols-outlined text-title-lg" aria-hidden="true">warning</span>
          </div>
          <div class="flex flex-col gap-0.5">
            <h2 id="cancel-modal-title" data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Cancel event?</h2>
            <p id="cancel-modal-event" data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Ballard Makers Market</p>
          </div>
        </div>
        <button type="button" onclick="closeCancelDialog()" aria-label="Close dialog" class="w-9 h-9 rounded flex items-center justify-center text-light-on-surface-variant hover:bg-light-surface-container-low cursor-pointer">
          <span class="material-symbols-outlined text-title-lg" aria-hidden="true">close</span>
        </button>
      </div>

      <div class="rounded-md bg-status-cancelled-bg/60 border border-status-cancelled-text/25 p-gutter-md">
        <p data-design-text-token="body-md" class="font-body text-body-md text-status-cancelled-text">
          All booked vendors will be refunded in full, and your staked bond will be shared equally among them. This action cannot be undone.
        </p>
      </div>

      <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
        <div class="flex items-center justify-between gap-gutter-sm">
          <span id="cancel-modal-booths-label" data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Vendor refunds (8 booths)</span>
          <span id="cancel-modal-escrow" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary tabular-nums">1,120.00 USDC</span>
        </div>
        <div class="flex items-center justify-between gap-gutter-sm">
          <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Staked bond shared with vendors</span>
          <span id="cancel-modal-bond" data-design-text-token="label-lg" class="font-label text-label-lg text-status-cancelled-text tabular-nums">250.00 USDC</span>
        </div>
        <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
          <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Bonus per booked booth</span>
          <span id="cancel-modal-share" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary tabular-nums">31.25 USDC</span>
        </div>
      </div>

      <div class="flex flex-col-reverse sm:flex-row sm:items-center justify-end gap-gutter-sm">
        <button type="button" onclick="closeCancelDialog()" class="px-gutter-lg py-2.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
          <span data-design-text-token="label-lg">Keep event</span>
        </button>
        <button type="button" onclick="closeCancelDialog()" class="px-gutter-lg py-2.5 rounded bg-status-cancelled-text text-on-accent font-label text-label-lg hover:opacity-90 transition-opacity duration-state-change cursor-pointer">
          <span data-design-text-token="label-lg">Confirm cancellation</span>
        </button>
      </div>
    </div>
  </div>
</template>
