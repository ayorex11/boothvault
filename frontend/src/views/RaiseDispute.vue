<!-- Ported from Stitch: boothvault_raise_a_dispute -->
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
            <h1 data-design-text-token="headline-lg" class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary text-balance">Raise a dispute</h1>
            <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant max-w-prose">Tell us what went wrong with your booth so our team can review the booking before funds are released.</p>
          </div>

          <!-- Dispute Window Countdown Badge -->
          <div role="status" class="inline-flex items-center gap-2 px-4 py-2 rounded-full bg-status-disputed-bg text-status-disputed-text border border-status-disputed-text/20 shrink-0 w-fit">
            <span class="material-symbols-outlined text-title-md" aria-hidden="true">schedule</span>
            <span data-design-text-token="label-lg" class="font-label text-label-lg tabular-nums">1h 42m left to dispute</span>
          </div>
        </div>
      </div>

      <!-- Two-Column Layout: Dispute Form (Left) + Booking Summary (Right) -->
      <div class="grid grid-cols-1 lg:grid-cols-12 gap-gutter-xl items-start">

        <!-- Left Column: Dispute Form -->
        <section aria-labelledby="dispute-form-heading" class="lg:col-span-7 bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col gap-gutter-lg">
          <div class="flex flex-col gap-1">
            <h2 id="dispute-form-heading" data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary">Describe the problem</h2>
            <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant text-balance">The dispute window closes Nov 7, 2026 at 8:00 PM.</p>
          </div>

          <!-- Quick Issue Chips -->
          <div class="flex flex-col gap-gutter-sm">
            <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Common issues (optional)</span>
            <div class="flex flex-wrap gap-gutter-sm" role="group" aria-label="Select common issue">
              <button type="button" onclick="selectIssue(this, &#39;No power or utilities at assigned booth&#39;)" class="issue-chip px-3 py-1.5 rounded-full bg-light-surface-container-low border border-light-outline-variant/70 text-light-primary hover:bg-light-surface-container transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-md" class="font-label text-label-md">Missing utilities</span>
              </button>
              <button type="button" onclick="selectIssue(this, &#39;Assigned booth space was unavailable&#39;)" class="issue-chip px-3 py-1.5 rounded-full bg-light-surface-container-low border border-light-outline-variant/70 text-light-primary hover:bg-light-surface-container transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-md" class="font-label text-label-md">Booth unavailable</span>
              </button>
              <button type="button" onclick="selectIssue(this, &#39;Event closed or ended early without notice&#39;)" class="issue-chip px-3 py-1.5 rounded-full bg-light-surface-container-low border border-light-outline-variant/70 text-light-primary hover:bg-light-surface-container transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-md" class="font-label text-label-md">Ended early</span>
              </button>
              <button type="button" onclick="selectIssue(this, &#39;Other issue with the event or organiser&#39;)" class="issue-chip px-3 py-1.5 rounded-full bg-light-surface-container-low border border-light-outline-variant/70 text-light-primary hover:bg-light-surface-container transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-md" class="font-label text-label-md">Other</span>
              </button>
            </div>
          </div>

          <!-- Problem Description Textarea -->
          <div class="flex flex-col gap-gutter-sm">
            <label for="dispute-reason" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">What happened?</label>
            <textarea id="dispute-reason" rows="5" placeholder="Explain what happened at the market (for example, your assigned booth wasn&#39;t available, utilities were missing, or the event closed early)..." class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-3 font-body text-body-md text-light-on-surface placeholder:text-light-on-surface-variant/70 focus:border-light-primary focus:ring-1 focus:ring-light-primary"></textarea>
            <div class="flex items-center justify-between gap-gutter-sm">
              <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Include booth number, time, and any messages from the organiser.</span>
            </div>
          </div>

          <!-- Escrow Lock Explanation Callout -->
          <div class="rounded-md bg-light-surface-container-low border border-light-outline-variant/60 p-gutter-md flex items-start gap-gutter-md">
            <div class="w-10 h-10 rounded-full bg-status-held-bg text-status-held-text flex items-center justify-center shrink-0">
              <span class="material-symbols-outlined text-title-md" aria-hidden="true">lock</span>
            </div>
            <div class="flex flex-col gap-1">
              <p data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Your payment stays locked until an administrator decides</p>
              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Opening a dispute pauses the automatic payout on Stellar. A BoothVault administrator will review your statement and the event record before releasing or refunding your 95.00 USDC.</p>
            </div>
          </div>

          <!-- Form Actions -->
          <div class="pt-gutter-sm border-t border-light-outline-variant/40 flex flex-col-reverse sm:flex-row sm:items-center justify-end gap-gutter-sm">
            <a href="#my-bookings" class="inline-flex items-center justify-center px-gutter-lg py-2.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change">
              <span data-design-text-token="label-lg">Cancel</span>
            </a>
            <button id="submit-dispute-btn" type="button" onclick="submitDispute()" class="inline-flex items-center justify-center gap-gutter-sm px-gutter-xl py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary active:scale-[0.99] transition-colors duration-state-change cursor-pointer">
              <span class="material-symbols-outlined text-title-md" aria-hidden="true">gavel</span>
              <span data-design-text-token="label-lg">Submit dispute</span>
            </button>
          </div>
        </section>

        <!-- Right Column: Booking Summary -->
        <aside aria-labelledby="booking-summary-heading" class="lg:col-span-5 bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col gap-gutter-lg">
          <div class="flex items-center justify-between gap-gutter-sm">
            <h2 id="booking-summary-heading" data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Booking summary</h2>
            <!-- COMPONENT: badge-status-held -->
            <span data-component-id="badge-status-held" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-held-bg text-status-held-text font-label text-label-md">
              <span class="w-1.5 h-1.5 rounded-full bg-status-held-text" aria-hidden="true"></span>
              <span data-design-text-token="label-md">Held</span>
            </span>
          </div>

          <!-- Event Preview -->
          <div class="flex items-center gap-gutter-md">
            <img src="/images/event-4.webp" alt="Fremont Vintage &amp; Vinyl outdoor market" class="w-20 h-20 rounded-md object-cover shrink-0 border border-light-outline-variant/40">
            <div class="flex flex-col gap-1 min-w-0">
              <h3 data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Fremont Vintage &amp; Vinyl</h3>
              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Nov 7, 2026 · Fremont Sunday Lot</p>
              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Booth #14 · Corner 10x10</p>
            </div>
          </div>

          <!-- Payment & Stellar Proof -->
          <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
            <div class="flex items-center justify-between gap-gutter-sm">
              <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Amount in escrow</span>
              <span data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">95.00 USDC</span>
            </div>
            <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm flex-wrap">
              <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Escrow contract</span>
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
