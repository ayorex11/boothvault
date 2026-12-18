<!-- Ported from Stitch: boothvault_event_detail -->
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
          <router-link to="/events" aria-current="page" data-design-text-token="label-lg" class="font-label text-label-lg text-accent border-b-2 border-accent pb-1 transition-colors duration-state-change">Events</router-link>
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
          <router-link to="/events" aria-current="page" data-design-text-token="label-lg" class="py-2 font-label text-label-lg text-accent">Events</router-link>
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

    <main id="top" class="flex-1 max-w-7xl w-full mx-auto px-5 md:px-page-x py-gutter-xl md:py-12 flex flex-col gap-gutter-lg">

      <!-- Breadcrumb Back Link -->
      <div>
        <router-link to="/events" class="inline-flex items-center gap-1.5 font-label text-label-lg text-light-on-surface-variant hover:text-light-primary transition-colors duration-state-change">
          <span class="material-symbols-outlined text-title-md" aria-hidden="true">arrow_back</span>
          <span data-design-text-token="label-lg">Back to events</span>
        </router-link>
      </div>

      <!-- Two-Column Event Detail Layout -->
      <div class="grid grid-cols-1 lg:grid-cols-12 gap-gutter-xl items-start">

        <!-- Left Side: Hero Image, Title, Description, Date, Location, Organiser Card -->
        <div class="lg:col-span-7 flex flex-col gap-gutter-xl">

          <!-- Hero Image -->
          <div class="rounded-lg overflow-hidden bg-light-surface-container border border-light-outline-variant/60 shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)]">
            <img src="/images/event-1.webp" alt="Portland Sunday Makers Market sunlit outdoor canopy booths" class="w-full h-64 sm:h-80 md:h-96 object-cover">
          </div>

          <!-- Event Header & Key Metadata -->
          <section class="flex flex-col gap-gutter-md">
            <div class="flex flex-wrap items-center gap-gutter-sm">
              <span class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-accent-soft text-on-accent-soft font-label text-label-md">
                <span data-design-text-token="label-md">Makers &amp; Craft</span>
              </span>
              <!-- COMPONENT: badge-status-held -->
              <span data-component-id="badge-status-held" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-status-held-bg text-status-held-text font-label text-label-md">
                <span class="w-1.5 h-1.5 rounded-full bg-status-held-text" aria-hidden="true"></span>
                <span data-design-text-token="label-md">Escrow active</span>
              </span>
            </div>

            <h1 data-design-text-token="headline-lg" class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary text-balance">Portland Sunday Makers Market</h1>

            <!-- Date & Location Strip -->
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-gutter-md p-gutter-md rounded-lg bg-light-surface-container-low border border-light-outline-variant/60">
              <div class="flex items-start gap-gutter-sm">
                <span class="material-symbols-outlined text-title-lg text-accent shrink-0 mt-0.5" aria-hidden="true">calendar_today</span>
                <div class="flex flex-col">
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant uppercase tracking-wider">Date &amp; time</span>
                  <span data-design-text-token="title-md" class="font-body text-title-md text-light-primary">Sunday, Oct 18, 2026</span>
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">9:00 AM – 4:00 PM PDT</span>
                </div>
              </div>
              <div class="flex items-start gap-gutter-sm">
                <span class="material-symbols-outlined text-title-lg text-accent shrink-0 mt-0.5" aria-hidden="true">location_on</span>
                <div class="flex flex-col">
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant uppercase tracking-wider">Location</span>
                  <span data-design-text-token="title-md" class="font-body text-title-md text-light-primary">Hawthorne Blvd &amp; SE 37th Ave</span>
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Portland, OR 97214</span>
                </div>
              </div>
            </div>

            <!-- Event Description -->
            <div class="flex flex-col gap-gutter-sm pt-gutter-xs">
              <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">About this market</h2>
              <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant max-w-prose text-pretty">
                Our flagship neighbourhood makers market brings 40+ local ceramicists, woodworkers, printmakers, and small-batch food producers to the heart of Hawthorne. Expect steady weekend foot traffic, live acoustic music, and a dedicated vendor load-in lane starting at 7:30 AM.
              </p>
              <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant max-w-prose text-pretty">
                Each booth reservation includes a 10×10ft marked outdoor space, complimentary Wi-Fi for point-of-sale readers, and access to shared power drops along the main walkway.
              </p>
            </div>
          </section>

          <!-- Organiser Card with Trust Badge & Stats -->
          <section aria-labelledby="organiser-card-heading">
            <!-- COMPONENT: card-elevated -->
            <article data-component-id="card-elevated" data-component-type="card" data-component-variant="elevated" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col gap-gutter-md">
              <div class="flex flex-wrap items-start justify-between gap-gutter-md">
                <div class="flex items-center gap-gutter-md">
                  <div class="w-12 h-12 rounded-full bg-light-primary text-light-on-primary flex items-center justify-center font-headline text-title-lg shrink-0">WP</div>
                  <div class="flex flex-col gap-0.5">
                    <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant uppercase tracking-wider">Event organiser</span>
                    <h2 id="organiser-card-heading" data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Willamette Pop-Up Collective</h2>
                  </div>
                </div>

                <!-- COMPONENT: chip-stellar-verified -->
                <a href="#stellar-bond" data-component-id="chip-stellar-verified" data-component-type="chip" data-component-variant="assist" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-light-surface-container-low border border-light-outline-variant/70 text-light-primary hover:bg-light-surface-container transition-colors duration-state-change">
                  <span class="material-symbols-outlined text-body-md text-status-released-text" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">check_circle</span>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-primary">Verified on Stellar</span>
                  <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">7a3f...91c2</span>
                  <span class="material-symbols-outlined text-body-sm text-light-on-surface-variant" aria-hidden="true">open_in_new</span>
                </a>
              </div>

              <!-- Trust Badge + Stats -->
              <div class="flex flex-wrap items-center justify-between gap-gutter-md pt-gutter-sm border-t border-light-outline-variant/40">
                <!-- COMPONENT: badge-trust-verified -->
                <div data-component-id="badge-trust-verified" data-component-type="badge" data-component-variant="trust" class="inline-flex flex-wrap items-center gap-gutter-sm px-3 py-1.5 rounded-full bg-light-surface-container-low border border-light-outline-variant/60">
                  <span class="inline-flex items-center gap-1 text-status-released-text font-label text-label-md">
                    <span class="material-symbols-outlined text-title-md" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">verified_user</span>
                    <span data-design-text-token="label-md">Verified</span>
                  </span>
                  <span class="text-light-outline-variant" aria-hidden="true">·</span>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant tabular-nums">24 completed · 0 cancelled · 0 disputes</span>
                </div>

                <div class="flex items-center gap-gutter-xs">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Staked bond:</span>
                  <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary tabular-nums">200.00 USDC</span>
                </div>
              </div>
            </article>
          </section>

        </div>

        <!-- Right Side: Sticky Booking Card -->
        <aside class="lg:col-span-5 lg:sticky lg:top-28 flex flex-col gap-gutter-md">
          <!-- COMPONENT: card-action -->
          <article data-component-id="card-action" data-component-type="card" data-component-variant="action" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_12px_32px_-8px_rgba(0,17,42,0.08)] flex flex-col gap-gutter-lg">
            <!-- Price & Booths Left -->
            <header class="flex flex-col gap-gutter-md">
              <div class="flex items-baseline justify-between gap-gutter-sm">
                <div class="flex flex-col">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Booth reservation fee</span>
                  <span data-design-text-token="headline-lg" class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary tabular-nums">10.00 USDC</span>
                </div>
                <span data-design-text-token="label-md" class="font-label text-label-md text-status-released-text bg-status-released-bg px-3 py-1 rounded-full">Escrow protected</span>
              </div>

              <!-- Booths left progress -->
              <div class="flex flex-col gap-1.5">
                <div class="flex items-center justify-between gap-gutter-sm">
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary tabular-nums">3 of 10 booths left</span>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant tabular-nums">70% booked</span>
                </div>
                <div class="w-full h-2 rounded-full bg-light-surface-container-high overflow-hidden" role="progressbar" aria-valuenow="70" aria-valuemin="0" aria-valuemax="100" aria-label="Booth availability">
                  <div class="h-full rounded-full bg-accent w-[70%]"></div>
                </div>
              </div>
            </header>

            <!-- How Your Money Is Protected -->
            <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
              <h2 data-design-text-token="title-md" class="font-body text-title-md text-light-primary">How your money is protected</h2>
              <ul class="flex flex-col gap-2.5">
                <li class="flex items-start gap-2.5">
                  <span class="material-symbols-outlined text-title-md text-status-released-text shrink-0 mt-0.5" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">lock</span>
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Held safely in escrow until the event ends</span>
                </li>
                <li class="flex items-start gap-2.5">
                  <span class="material-symbols-outlined text-title-md text-status-released-text shrink-0 mt-0.5" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">shield</span>
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Full refund plus a share of the organiser&#39;s bond if the event is cancelled</span>
                </li>
                <li class="flex items-start gap-2.5">
                  <span class="material-symbols-outlined text-title-md text-status-released-text shrink-0 mt-0.5" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">schedule</span>
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">48-hour dispute window after the event before funds release</span>
                </li>
              </ul>
            </div>

            <!-- Primary CTA -->
            <!-- COMPONENT: button-primary -->
            <button data-component-id="button-primary" data-component-type="button" data-component-variant="primary" type="button" onclick="openConfirmModal()" class="w-full inline-flex items-center justify-center gap-gutter-sm px-gutter-lg py-3.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary active:scale-[0.99] focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent transition-colors duration-state-change ease-state-change cursor-pointer">
              <span data-design-text-token="label-lg">Reserve booth and deposit 10 USDC</span>
            </button>

            <!-- Collapsible Payment Agreement -->
            <div class="border-t border-light-outline-variant/50 pt-gutter-md">
              <button id="agreement-toggle" type="button" aria-expanded="false" aria-controls="agreement-content" onclick="toggleAgreement()" class="w-full flex items-center justify-between gap-gutter-sm text-left py-1 cursor-pointer group">
                <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary group-hover:text-accent transition-colors duration-state-change">Payment agreement</span>
                <span id="agreement-chevron" class="material-symbols-outlined text-title-lg text-light-on-surface-variant transition-transform duration-state-change" aria-hidden="true">expand_more</span>
              </button>
              <div id="agreement-content" hidden class="pt-gutter-sm flex flex-col gap-2">
                <div class="flex items-center justify-between gap-gutter-sm">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Dispute window length</span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary">48 hours after event end</span>
                </div>
                <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant text-pretty">
                  If the organiser cancels before check-in, your 10.00 USDC deposit is refunded automatically along with an equal share of the 200.00 USDC organiser bond. If no dispute is raised within 48 hours after the event closes, funds release to the organiser.
                </p>
              </div>
            </div>
          </article>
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

  <!-- Interactive Wallet Confirmation Modal (hidden by default on this frame; open on click) -->
  <div id="confirm-modal" hidden role="dialog" aria-modal="true" aria-labelledby="modal-title" class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-light-scrim/50">
    <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg max-w-md w-full p-gutter-xl shadow-[0_24px_48px_-12px_rgba(0,17,42,0.18)] flex flex-col gap-gutter-lg">
      <div class="flex items-start justify-between gap-gutter-md">
        <div class="flex flex-col gap-1">
          <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant uppercase tracking-wider">Wallet confirmation</span>
          <h2 id="modal-title" data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary">Confirm booth deposit</h2>
        </div>
        <button type="button" onclick="closeConfirmModal()" aria-label="Close modal" class="inline-flex items-center justify-center w-9 h-9 rounded-full hover:bg-light-surface-container-low text-light-on-surface-variant cursor-pointer">
          <span class="material-symbols-outlined text-title-lg" aria-hidden="true">close</span>
        </button>
      </div>

      <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-md">
        <div class="flex items-center justify-between gap-gutter-sm">
          <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Amount</span>
          <span data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">10.00 USDC</span>
        </div>
        <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
          <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Destination</span>
          <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary">BoothVault escrow contract</span>
        </div>
        <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
          <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Network fee</span>
          <span data-design-text-token="mono-sm" class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">0.00001 XLM</span>
        </div>
      </div>

      <div class="grid grid-cols-2 gap-gutter-md">
        <button type="button" onclick="closeConfirmModal()" class="inline-flex items-center justify-center px-gutter-md py-3 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low cursor-pointer">
          <span data-design-text-token="label-lg">Cancel</span>
        </button>
        <button type="button" onclick="closeConfirmModal()" class="inline-flex items-center justify-center px-gutter-md py-3 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary cursor-pointer">
          <span data-design-text-token="label-lg">Confirm</span>
        </button>
      </div>
    </div>
  </div>
</template>
