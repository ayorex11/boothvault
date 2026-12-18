<!-- Ported from Stitch: boothvault_dispute_status -->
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

      <!-- Breadcrumb & Page Header -->
      <div class="flex flex-col gap-gutter-sm">
        <router-link to="/bookings" class="inline-flex items-center gap-1.5 text-light-on-surface-variant hover:text-light-primary transition-colors duration-state-change w-fit">
          <span class="material-symbols-outlined text-body-md" aria-hidden="true">arrow_back</span>
          <span data-design-text-token="label-md" class="font-label text-label-md">Back to My Bookings</span>
        </router-link>

        <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-gutter-md">
          <div class="flex flex-col gap-gutter-xs">
            <div class="flex flex-wrap items-center gap-gutter-sm">
              <h1 data-design-text-token="headline-lg" class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary text-balance">Dispute #DSP-402</h1>
              <!-- COMPONENT: badge-status-disputed -->
              <span data-component-id="badge-status-disputed" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-disputed-bg text-status-disputed-text font-label text-label-md">
                <span class="w-1.5 h-1.5 rounded-full bg-status-disputed-text" aria-hidden="true"></span>
                <span data-design-text-token="label-md">Disputed</span>
              </span>
            </div>
            <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant">Opened Nov 7, 2026 · Fremont Vintage &amp; Vinyl · Booth #14</p>
          </div>

          <div class="inline-flex items-center gap-2 px-4 py-2 rounded-full bg-status-held-bg text-status-held-text shrink-0 w-fit">
            <span class="material-symbols-outlined text-title-md" aria-hidden="true">lock</span>
            <span data-design-text-token="label-lg" class="font-label text-label-lg tabular-nums">95.00 USDC locked in escrow</span>
          </div>
        </div>
      </div>

      <!-- Two-Column Layout: Timeline & Admin Message (Left) + Booking Summary (Right) -->
      <div class="grid grid-cols-1 lg:grid-cols-12 gap-gutter-xl items-start">

        <!-- Left Column -->
        <div class="lg:col-span-7 flex flex-col gap-gutter-lg">

          <!-- Status Timeline Card -->
          <section aria-labelledby="timeline-heading" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col gap-gutter-lg">
            <h2 id="timeline-heading" data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary">Dispute timeline</h2>

            <ol class="flex flex-col gap-gutter-lg">
              <!-- Step 1: Completed -->
              <li class="flex items-start gap-gutter-md">
                <span class="w-7 h-7 rounded-full bg-status-released-bg text-status-released-text flex items-center justify-center shrink-0 mt-0.5">
                  <span class="material-symbols-outlined text-body-md" aria-hidden="true">check</span>
                </span>
                <div class="flex flex-col gap-1">
                  <span data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Dispute opened</span>
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Nov 7, 2026 at 6:18 PM · Vendor submitted claim for Booth #14</span>
                </div>
              </li>

              <!-- Step 2: Completed -->
              <li class="flex items-start gap-gutter-md">
                <span class="w-7 h-7 rounded-full bg-status-released-bg text-status-released-text flex items-center justify-center shrink-0 mt-0.5">
                  <span class="material-symbols-outlined text-body-md" aria-hidden="true">check</span>
                </span>
                <div class="flex flex-col gap-1.5">
                  <span data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Escrow locked on Stellar</span>
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Nov 7, 2026 at 6:18 PM · Automatic payout paused while under review</span>
                  <a href="#tx-lock" data-component-id="chip-stellar-verified" data-component-type="chip" data-component-variant="assist" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-light-surface-container-lowest border border-light-outline-variant/70 text-light-primary hover:bg-light-surface-container transition-colors duration-state-change w-fit">
                    <span class="material-symbols-outlined text-body-md text-status-released-text" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">check_circle</span>
                    <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-primary">Verified on Stellar</span>
                    <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">7d91...3a0f</span>
                    <span class="material-symbols-outlined text-body-sm text-light-on-surface-variant" aria-hidden="true">open_in_new</span>
                  </a>
                </div>
              </li>

              <!-- Step 3: Active -->
              <li class="flex items-start gap-gutter-md">
                <span class="w-7 h-7 rounded-full bg-status-disputed-bg text-status-disputed-text flex items-center justify-center shrink-0 mt-0.5">
                  <span class="w-2.5 h-2.5 rounded-full bg-status-disputed-text" aria-hidden="true"></span>
                </span>
                <div class="flex flex-col gap-1">
                  <span data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Admin review in progress</span>
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">BoothVault Resolution Team is reviewing booth check-in logs and organiser response</span>
                </div>
              </li>

              <!-- Step 4: Pending -->
              <li class="flex items-start gap-gutter-md">
                <span class="w-7 h-7 rounded-full bg-light-surface-container-high text-light-on-surface-variant flex items-center justify-center shrink-0 mt-0.5">
                  <span class="w-2 h-2 rounded-full bg-light-on-surface-variant/50" aria-hidden="true"></span>
                </span>
                <div class="flex flex-col gap-1">
                  <span data-design-text-token="title-md" class="font-headline text-title-md text-light-on-surface-variant">Final decision &amp; payout</span>
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">95.00 USDC will be refunded to your wallet or released to the organiser</span>
                </div>
              </li>
            </ol>
          </section>

          <!-- Read-Only Message from Admin -->
          <section aria-labelledby="admin-msg-heading" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col gap-gutter-md">
            <div class="flex flex-wrap items-center justify-between gap-gutter-sm">
              <div class="flex items-center gap-gutter-sm">
                <span class="material-symbols-outlined text-title-lg text-light-primary" aria-hidden="true">support_agent</span>
                <h2 id="admin-msg-heading" data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Message from administrator</h2>
              </div>
              <span class="inline-flex items-center gap-1 px-2.5 py-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/60 text-light-on-surface-variant">
                <span class="material-symbols-outlined text-body-sm" aria-hidden="true">visibility</span>
                <span data-design-text-token="label-sm" class="font-label text-label-sm">Read-only</span>
              </span>
            </div>

            <div class="rounded-md bg-light-surface-container-low border border-light-outline-variant/60 p-gutter-md flex flex-col gap-gutter-sm">
              <div class="flex flex-wrap items-center justify-between gap-gutter-sm">
                <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">BoothVault Resolution Team</span>
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Nov 7, 2026 at 7:05 PM</span>
              </div>
              <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface">
                We have received your dispute for Booth #14 at Fremont Vintage &amp; Vinyl and locked the 95.00 USDC escrow payment. We have requested power-hookup verification from the organiser (Cascade Pop-Up Collective) and will issue a final decision within 24 hours.
              </p>
            </div>
          </section>

          <!-- Vendor's Submitted Statement -->
          <section aria-labelledby="vendor-claim-heading" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg shadow-[0_4px_16px_-4px_rgba(0,17,42,0.04)] flex flex-col gap-gutter-sm">
            <h2 id="vendor-claim-heading" data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Your submitted statement</h2>
            <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant">
              “Missing utilities: Booth #14 was advertised with a 15A power hookup, but no power drop was available on site and no alternative booth was offered.”
            </p>
          </section>

        </div>

        <!-- Right Column: Booking Summary -->
        <aside aria-labelledby="booking-summary-heading" class="lg:col-span-5 bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col gap-gutter-lg">
          <h2 id="booking-summary-heading" data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Booking summary</h2>

          <!-- Event Preview -->
          <div class="flex items-center gap-gutter-md">
            <img src="/images/event-4.webp" alt="Fremont Vintage &amp; Vinyl outdoor market" class="w-20 h-20 rounded-md object-cover shrink-0 border border-light-outline-variant/40">
            <div class="flex flex-col gap-1 min-w-0">
              <h3 data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Fremont Vintage &amp; Vinyl</h3>
              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Nov 7, 2026 · Fremont Sunday Lot</p>
              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Booth #14 · Corner 10x10</p>
            </div>
          </div>

          <!-- Escrow Lock Details -->
          <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
            <div class="flex items-center justify-between gap-gutter-sm">
              <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Locked amount</span>
              <span data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">95.00 USDC</span>
            </div>
            <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm flex-wrap">
              <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Original deposit</span>
              <a href="#tx-1" data-component-id="chip-stellar-verified" data-component-type="chip" data-component-variant="assist" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-light-surface-container-lowest border border-light-outline-variant/70 text-light-primary hover:bg-light-surface-container transition-colors duration-state-change">
                <span class="material-symbols-outlined text-body-md text-status-released-text" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">check_circle</span>
                <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-primary">Verified on Stellar</span>
                <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">4c8e...20b1</span>
                <span class="material-symbols-outlined text-body-sm text-light-on-surface-variant" aria-hidden="true">open_in_new</span>
              </a>
            </div>
          </div>

          <!-- Organiser Trust Badge -->
          <div class="pt-gutter-sm border-t border-light-outline-variant/40 flex flex-col gap-gutter-sm">
            <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Organiser</span>
            <div class="flex items-center justify-between gap-gutter-sm flex-wrap">
              <span data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Cascade Pop-Up Collective</span>
              <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant tabular-nums">Bond: 250.00 USDC</span>
            </div>
            <div class="flex flex-wrap items-center gap-gutter-sm">
              <span data-component-id="badge-trust-trusted" data-component-type="badge" data-component-variant="trust" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-status-released-bg text-status-released-text">
                <span class="material-symbols-outlined text-body-md" aria-hidden="true">shield</span>
                <span data-design-text-token="label-md" class="font-label text-label-md">Trusted</span>
              </span>
              <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant tabular-nums">18 completed · 0 cancelled · 0 disputes</span>
            </div>
          </div>

          <router-link to="/bookings" class="inline-flex items-center justify-center px-gutter-lg py-2.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change">
            <span data-design-text-token="label-lg">Back to My Bookings</span>
          </router-link>
        </aside>

      </div>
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
