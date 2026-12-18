<!-- Ported from Stitch: boothvault_admin_dispute_resolution -->
<template>
<div class="min-h-screen flex flex-col">

    <!-- Top Navigation Bar (Shared App Shell) -->
    <header class="sticky top-0 z-30 bg-light-surface-container-lowest border-b border-light-outline-variant/60">
      <div class="max-w-7xl mx-auto px-5 md:px-page-x h-20 flex items-center justify-between gap-gutter-md">

        <!-- Brand Mark + Admin Badge -->
        <div class="flex items-center gap-gutter-sm shrink-0">
          <router-link to="/" class="inline-flex items-center gap-2.5 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-light-primary rounded-sm">
            <svg width="32" height="32" viewBox="0 0 32 32" fill="none" aria-hidden="true">
              <rect width="32" height="32" rx="8" fill="#00112A"></rect>
              <path d="M8 12.5C8 11.1193 9.11929 10 10.5 10H21.5C22.8807 10 24 11.1193 24 12.5V21.5C24 22.8807 22.8807 24 21.5 24H10.5C9.11929 24 8 22.8807 8 21.5V12.5Z" stroke="#FFFFFF" stroke-width="2"></path>
              <path d="M12 10V8.5C12 7.67157 12.6716 7 13.5 7H18.5C19.3284 7 20 7.67157 20 8.5V10" stroke="#C94227" stroke-width="2" stroke-linecap="round"></path>
              <circle cx="16" cy="17" r="2.25" fill="#C94227"></circle>
            </svg>
            <span data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">BoothVault</span>
          </router-link>
          <span class="hidden sm:inline-flex px-2.5 py-0.5 rounded-full bg-light-primary text-light-on-primary">
            <span data-design-text-token="label-sm" class="font-label text-label-sm">Admin</span>
          </span>
        </div>

        <!-- Desktop Navigation Links -->
        <nav aria-label="Primary navigation" class="hidden lg:flex items-center gap-gutter-lg">
          <router-link to="/events" data-design-text-token="label-lg" class="font-label text-label-lg text-light-on-surface-variant hover:text-light-primary transition-colors duration-state-change">Events</router-link>
          <router-link to="/marketplace" data-design-text-token="label-lg" class="font-label text-label-lg text-light-on-surface-variant hover:text-light-primary transition-colors duration-state-change">Marketplace</router-link>
          <router-link to="/bookings" data-design-text-token="label-lg" class="font-label text-label-lg text-light-on-surface-variant hover:text-light-primary transition-colors duration-state-change">My Bookings</router-link>
          <router-link to="/organiser" data-design-text-token="label-lg" class="font-label text-label-lg text-light-on-surface-variant hover:text-light-primary transition-colors duration-state-change">Organiser</router-link>
          <a href="#admin" aria-current="page" data-design-text-token="label-lg" class="font-label text-label-lg text-accent border-b-2 border-accent pb-1 transition-colors duration-state-change">Disputes</a>
        </nav>

        <!-- Right Controls: Connected Wallet + Mobile Menu -->
        <div class="flex items-center gap-gutter-sm md:gap-gutter-md">
          <button id="wallet-connect-btn" data-component-id="button-with-icon" data-component-type="button" data-component-variant="with-icon" type="button" class="inline-flex items-center justify-center gap-1.5 sm:gap-gutter-sm px-3 sm:px-gutter-md py-2 sm:py-2.5 rounded bg-light-surface-container-low text-light-primary border border-light-outline-variant font-label text-label-lg shrink-0">
            <span id="wallet-icon" class="material-symbols-outlined text-title-md hidden sm:inline-block text-status-released-text" aria-hidden="true">verified</span>
            <span id="wallet-label" data-design-text-token="mono-sm" class="font-mono text-mono-sm tabular-nums">G7F2...QS4</span>
          </button>

          <button id="mobile-menu-btn" data-component-id="button-icon" data-component-type="button" data-component-variant="icon" type="button" aria-label="Toggle navigation menu" aria-expanded="false" onclick="toggleMobileMenu()" class="lg:hidden inline-flex items-center justify-center w-10 h-10 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant hover:bg-light-surface-container-low cursor-pointer">
            <span id="mobile-menu-icon" class="material-symbols-outlined text-title-lg" aria-hidden="true">menu</span>
          </button>
        </div>
      </div>

      <!-- Mobile Navigation Drawer -->
      <div id="mobile-menu" hidden class="lg:hidden border-t border-light-outline-variant/60 bg-light-surface-container-lowest px-5 py-gutter-md">
        <nav aria-label="Mobile navigation" class="flex flex-col gap-gutter-sm">
          <router-link to="/events" data-design-text-token="label-lg" class="py-2 font-label text-label-lg text-light-primary">Events</router-link>
          <router-link to="/marketplace" data-design-text-token="label-lg" class="py-2 font-label text-label-lg text-light-primary">Marketplace</router-link>
          <router-link to="/bookings" data-design-text-token="label-lg" class="py-2 font-label text-label-lg text-light-primary">My Bookings</router-link>
          <router-link to="/organiser" data-design-text-token="label-lg" class="py-2 font-label text-label-lg text-light-primary">Organiser</router-link>
          <a href="#admin" aria-current="page" data-design-text-token="label-lg" class="py-2 font-label text-label-lg text-accent">Disputes</a>
        </nav>
      </div>
    </header>

    <main id="top" class="flex-1 max-w-7xl w-full mx-auto px-5 md:px-page-x py-section-sm md:py-12 flex flex-col gap-gutter-xl">

      <!-- Page Header -->
      <section aria-labelledby="admin-heading" class="flex flex-col sm:flex-row sm:items-end justify-between gap-gutter-md">
        <div class="flex flex-col gap-gutter-xs">
          <h1 id="admin-heading" data-design-text-token="headline-lg" class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary text-balance">Dispute resolution queue</h1>
          <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant max-w-prose">Review open escrow disputes and issue final on-chain payouts to either the vendor or the organiser.</p>
        </div>

        <div class="inline-flex items-center gap-2 px-4 py-2 rounded-full bg-status-disputed-bg text-status-disputed-text shrink-0 w-fit">
          <span class="material-symbols-outlined text-title-md" aria-hidden="true">gavel</span>
          <span id="queue-count" data-design-text-token="label-lg" class="font-label text-label-lg tabular-nums">3 open · 445.00 USDC locked</span>
        </div>
      </section>

      <!-- Queue of Disputed Bookings -->
      <section aria-label="Disputed bookings queue" class="flex flex-col gap-gutter-lg">

        <!-- Dispute 1 -->
        <article id="dispute-card-402" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col gap-gutter-lg">
          <header class="flex flex-wrap items-start justify-between gap-gutter-md">
            <div class="flex flex-col gap-1">
              <div class="flex flex-wrap items-center gap-gutter-sm">
                <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant">#DSP-402</span>
                <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Fremont Vintage &amp; Vinyl</h2>
                <span data-component-id="badge-status-disputed" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-disputed-bg text-status-disputed-text font-label text-label-md">
                  <span class="w-1.5 h-1.5 rounded-full bg-status-disputed-text" aria-hidden="true"></span>
                  <span data-design-text-token="label-md">Disputed</span>
                </span>
              </div>
              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Nov 7, 2026 · Booth #14 · Opened Nov 7 at 6:18 PM</p>
            </div>

            <div class="flex flex-col items-start sm:items-end gap-1.5">
              <span data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary tabular-nums">95.00 USDC</span>
              <a href="#tx-402" data-component-id="chip-stellar-verified" data-component-type="chip" data-component-variant="assist" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/70 text-light-primary hover:bg-light-surface-container transition-colors duration-state-change">
                <span class="material-symbols-outlined text-body-md text-status-released-text" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">check_circle</span>
                <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-primary">Verified on Stellar</span>
                <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">7d91...3a0f</span>
                <span class="material-symbols-outlined text-body-sm text-light-on-surface-variant" aria-hidden="true">open_in_new</span>
              </a>
            </div>
          </header>

          <!-- Parties Row -->
          <div class="grid grid-cols-1 md:grid-cols-2 gap-gutter-md">
            <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-1">
              <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Vendor</span>
              <span data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Cedar &amp; Clay Studio</span>
              <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant">G4K9...1M2</span>
            </div>

            <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-1.5">
              <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Organiser</span>
              <div class="flex flex-wrap items-center gap-gutter-sm">
                <span data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Cascade Pop-Up Collective</span>
                <span data-component-id="badge-trust-trusted" data-component-type="badge" data-component-variant="trust" class="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full bg-status-released-bg text-status-released-text">
                  <span class="material-symbols-outlined text-body-sm" aria-hidden="true">shield</span>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm">Trusted</span>
                </span>
              </div>
              <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant tabular-nums">18 completed · 0 cancelled · 0 disputes</span>
            </div>
          </div>

          <!-- Vendor Description -->
          <div class="rounded-md border border-light-outline-variant/60 p-gutter-md flex flex-col gap-1">
            <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Vendor description</span>
            <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface">
              “Missing utilities: Booth #14 was advertised with a 15A power hookup, but no power drop was available on site and no alternative booth was offered.”
            </p>
          </div>

          <!-- Resolution Actions -->
          <footer class="pt-gutter-sm border-t border-light-outline-variant/40 flex flex-wrap items-center justify-end gap-gutter-sm">
            <button type="button" onclick="openResolveDialog(&#39;dispute-card-402&#39;, &#39;#DSP-402&#39;, &#39;Fremont Vintage &amp; Vinyl&#39;, &#39;Pay organiser&#39;, &#39;Cascade Pop-Up Collective&#39;, &#39;95.00 USDC&#39;)" class="px-gutter-lg py-2.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
              <span data-design-text-token="label-lg">Pay organiser</span>
            </button>
            <button type="button" onclick="openResolveDialog(&#39;dispute-card-402&#39;, &#39;#DSP-402&#39;, &#39;Fremont Vintage &amp; Vinyl&#39;, &#39;Refund vendor&#39;, &#39;Cedar &amp; Clay Studio&#39;, &#39;95.00 USDC&#39;)" class="px-gutter-lg py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
              <span data-design-text-token="label-lg">Refund vendor</span>
            </button>
          </footer>
        </article>

        <!-- Dispute 2 -->
        <article id="dispute-card-398" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col gap-gutter-lg">
          <header class="flex flex-wrap items-start justify-between gap-gutter-md">
            <div class="flex flex-col gap-1">
              <div class="flex flex-wrap items-center gap-gutter-sm">
                <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant">#DSP-398</span>
                <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Capital Ceramics Expo</h2>
                <span data-component-id="badge-status-disputed" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-disputed-bg text-status-disputed-text font-label text-label-md">
                  <span class="w-1.5 h-1.5 rounded-full bg-status-disputed-text" aria-hidden="true"></span>
                  <span data-design-text-token="label-md">Disputed</span>
                </span>
              </div>
              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Nov 3, 2026 · Booth #04 · Opened Nov 3 at 8:40 PM</p>
            </div>

            <div class="flex flex-col items-start sm:items-end gap-1.5">
              <span data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary tabular-nums">180.00 USDC</span>
              <a href="#tx-398" data-component-id="chip-stellar-verified" data-component-type="chip" data-component-variant="assist" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/70 text-light-primary hover:bg-light-surface-container transition-colors duration-state-change">
                <span class="material-symbols-outlined text-body-md text-status-released-text" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">check_circle</span>
                <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-primary">Verified on Stellar</span>
                <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">3b2f...91c4</span>
                <span class="material-symbols-outlined text-body-sm text-light-on-surface-variant" aria-hidden="true">open_in_new</span>
              </a>
            </div>
          </header>

          <div class="grid grid-cols-1 md:grid-cols-2 gap-gutter-md">
            <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-1">
              <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Vendor</span>
              <span data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Oakwood Roasters</span>
              <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant">G8R1...9P0</span>
            </div>

            <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-1.5">
              <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Organiser</span>
              <div class="flex flex-wrap items-center gap-gutter-sm">
                <span data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Pacific Craft Guild</span>
                <span data-component-id="badge-trust-verified" data-component-type="badge" data-component-variant="trust" class="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full bg-status-held-bg text-status-held-text">
                  <span class="material-symbols-outlined text-body-sm" aria-hidden="true">verified_user</span>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm">Verified</span>
                </span>
              </div>
              <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant tabular-nums">42 completed · 0 cancelled · 0 disputes</span>
            </div>
          </div>

          <div class="rounded-md border border-light-outline-variant/60 p-gutter-md flex flex-col gap-1">
            <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Vendor description</span>
            <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface">
              “Ended early: The indoor hall doors were locked 2 hours before the published 6:00 PM closing time due to a venue scheduling conflict.”
            </p>
          </div>

          <footer class="pt-gutter-sm border-t border-light-outline-variant/40 flex flex-wrap items-center justify-end gap-gutter-sm">
            <button type="button" onclick="openResolveDialog(&#39;dispute-card-398&#39;, &#39;#DSP-398&#39;, &#39;Capital Ceramics Expo&#39;, &#39;Pay organiser&#39;, &#39;Pacific Craft Guild&#39;, &#39;180.00 USDC&#39;)" class="px-gutter-lg py-2.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
              <span data-design-text-token="label-lg">Pay organiser</span>
            </button>
            <button type="button" onclick="openResolveDialog(&#39;dispute-card-398&#39;, &#39;#DSP-398&#39;, &#39;Capital Ceramics Expo&#39;, &#39;Refund vendor&#39;, &#39;Oakwood Roasters&#39;, &#39;180.00 USDC&#39;)" class="px-gutter-lg py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
              <span data-design-text-token="label-lg">Refund vendor</span>
            </button>
          </footer>
        </article>

        <!-- Dispute 3 -->
        <article id="dispute-card-391" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col gap-gutter-lg">
          <header class="flex flex-wrap items-start justify-between gap-gutter-md">
            <div class="flex flex-col gap-1">
              <div class="flex flex-wrap items-center gap-gutter-sm">
                <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant">#DSP-391</span>
                <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Harbor Bakery Pop-Up</h2>
                <span data-component-id="badge-status-disputed" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-disputed-bg text-status-disputed-text font-label text-label-md">
                  <span class="w-1.5 h-1.5 rounded-full bg-status-disputed-text" aria-hidden="true"></span>
                  <span data-design-text-token="label-md">Disputed</span>
                </span>
              </div>
              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Oct 29, 2026 · Booth #09 · Opened Oct 29 at 5:15 PM</p>
            </div>

            <div class="flex flex-col items-start sm:items-end gap-1.5">
              <span data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary tabular-nums">170.00 USDC</span>
              <a href="#tx-391" data-component-id="chip-stellar-verified" data-component-type="chip" data-component-variant="assist" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/70 text-light-primary hover:bg-light-surface-container transition-colors duration-state-change">
                <span class="material-symbols-outlined text-body-md text-status-released-text" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">check_circle</span>
                <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-primary">Verified on Stellar</span>
                <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">6e18...44a2</span>
                <span class="material-symbols-outlined text-body-sm text-light-on-surface-variant" aria-hidden="true">open_in_new</span>
              </a>
            </div>
          </header>

          <div class="grid grid-cols-1 md:grid-cols-2 gap-gutter-md">
            <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-1">
              <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Vendor</span>
              <span data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Loom &amp; Linen</span>
              <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant">G2V7...4X8</span>
            </div>

            <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-1.5">
              <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Organiser</span>
              <div class="flex flex-wrap items-center gap-gutter-sm">
                <span data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Harbor Events Co.</span>
                <span data-component-id="badge-trust-new" data-component-type="badge" data-component-variant="trust" class="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full bg-light-surface-container text-light-on-surface-variant">
                  <span class="material-symbols-outlined text-body-sm" aria-hidden="true">shield</span>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm">New</span>
                </span>
              </div>
              <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant tabular-nums">2 completed · 1 cancelled · 1 dispute</span>
            </div>
          </div>

          <div class="rounded-md border border-light-outline-variant/60 p-gutter-md flex flex-col gap-1">
            <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Vendor description</span>
            <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface">
              “Booth unavailable: Our assigned 10x10 space was double-booked to another vendor when we arrived at 8:00 AM setup.”
            </p>
          </div>

          <footer class="pt-gutter-sm border-t border-light-outline-variant/40 flex flex-wrap items-center justify-end gap-gutter-sm">
            <button type="button" onclick="openResolveDialog(&#39;dispute-card-391&#39;, &#39;#DSP-391&#39;, &#39;Harbor Bakery Pop-Up&#39;, &#39;Pay organiser&#39;, &#39;Harbor Events Co.&#39;, &#39;170.00 USDC&#39;)" class="px-gutter-lg py-2.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
              <span data-design-text-token="label-lg">Pay organiser</span>
            </button>
            <button type="button" onclick="openResolveDialog(&#39;dispute-card-391&#39;, &#39;#DSP-391&#39;, &#39;Harbor Bakery Pop-Up&#39;, &#39;Refund vendor&#39;, &#39;Loom &amp; Linen&#39;, &#39;170.00 USDC&#39;)" class="px-gutter-lg py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
              <span data-design-text-token="label-lg">Refund vendor</span>
            </button>
          </footer>
        </article>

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

  <!-- Confirmation Dialog for Pay Organiser / Refund Vendor -->
  <div id="resolve-modal" hidden role="dialog" aria-modal="true" aria-labelledby="resolve-modal-title" class="fixed inset-0 z-50 bg-light-scrim/60 flex items-center justify-center p-5">
    <div class="bg-light-surface-container-lowest border border-light-outline-variant/70 rounded-lg max-w-lg w-full p-gutter-lg md:p-gutter-xl shadow-[0_16px_40px_-8px_rgba(0,17,42,0.20)] flex flex-col gap-gutter-lg">
      <div class="flex items-start justify-between gap-gutter-md">
        <div class="flex items-center gap-gutter-md">
          <div class="w-11 h-11 rounded-full bg-status-disputed-bg text-status-disputed-text flex items-center justify-center shrink-0">
            <span class="material-symbols-outlined text-title-lg" aria-hidden="true">gavel</span>
          </div>
          <div class="flex flex-col gap-0.5">
            <h2 id="resolve-modal-title" data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Confirm resolution</h2>
            <p id="resolve-modal-subtitle" data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">#DSP-402 · Fremont Vintage &amp; Vinyl</p>
          </div>
        </div>
        <button type="button" onclick="closeResolveDialog()" aria-label="Close dialog" class="w-9 h-9 rounded flex items-center justify-center text-light-on-surface-variant hover:bg-light-surface-container-low cursor-pointer">
          <span class="material-symbols-outlined text-title-lg" aria-hidden="true">close</span>
        </button>
      </div>

      <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
        <div class="flex items-center justify-between gap-gutter-sm">
          <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Decision</span>
          <span id="resolve-modal-action" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Refund vendor</span>
        </div>
        <div class="flex items-center justify-between gap-gutter-sm">
          <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Recipient</span>
          <span id="resolve-modal-recipient" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Cedar &amp; Clay Studio</span>
        </div>
        <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
          <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Escrow payout</span>
          <span id="resolve-modal-amount" data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">95.00 USDC</span>
        </div>
      </div>

      <div class="rounded-md bg-status-disputed-bg/60 border border-status-disputed-text/25 p-gutter-md flex items-start gap-gutter-sm">
        <span class="material-symbols-outlined text-title-md text-status-disputed-text shrink-0 mt-0.5" aria-hidden="true">info</span>
        <p data-design-text-token="body-md" class="font-body text-body-md text-status-disputed-text">
          This outcome is final and permanently recorded on-chain. The locked USDC will be transferred immediately and cannot be reversed.
        </p>
      </div>

      <div class="flex flex-col-reverse sm:flex-row sm:items-center justify-end gap-gutter-sm">
        <button type="button" onclick="closeResolveDialog()" class="px-gutter-lg py-2.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
          <span data-design-text-token="label-lg">Cancel</span>
        </button>
        <button type="button" onclick="confirmResolve()" class="px-gutter-lg py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
          <span data-design-text-token="label-lg">Confirm &amp; record on-chain</span>
        </button>
      </div>
    </div>
  </div>
</template>
