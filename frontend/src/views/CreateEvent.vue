<!-- Ported from Stitch: boothvault_create_event -->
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

      <!-- Breadcrumb & Header -->
      <div class="flex flex-col gap-gutter-sm">
        <router-link to="/organiser" class="inline-flex items-center gap-1.5 text-light-on-surface-variant hover:text-light-primary transition-colors duration-state-change w-fit">
          <span class="material-symbols-outlined text-body-md" aria-hidden="true">arrow_back</span>
          <span data-design-text-token="label-md" class="font-label text-label-md">Back to Organiser dashboard</span>
        </router-link>

        <div class="flex flex-col gap-gutter-xs">
          <h1 data-design-text-token="headline-lg" class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary text-balance">Create event</h1>
          <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant max-w-prose">Publish your market on BoothVault, set booth pricing in USDC, and stake your organiser bond.</p>
        </div>
      </div>

      <!-- 4-Step Progress Indicator -->
      <nav aria-label="Event creation progress" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-md md:p-gutter-lg shadow-[0_4px_16px_-4px_rgba(0,17,42,0.04)]">
        <ol class="grid grid-cols-2 md:grid-cols-4 gap-gutter-sm md:gap-gutter-md">
          <li>
            <button id="step-tab-1" type="button" onclick="goToStep(1)" class="w-full flex items-center gap-2.5 p-2 rounded-md bg-accent-soft/60 text-left cursor-pointer transition-colors duration-state-change">
              <span id="step-badge-1" class="w-7 h-7 rounded-full bg-accent text-on-accent flex items-center justify-center shrink-0 font-label text-label-md tabular-nums">1</span>
              <span class="flex flex-col min-w-0">
                <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary">Details</span>
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant truncate">Title &amp; photo</span>
              </span>
            </button>
          </li>
          <li>
            <button id="step-tab-2" type="button" onclick="goToStep(2)" class="w-full flex items-center gap-2.5 p-2 rounded-md hover:bg-light-surface-container-low text-left cursor-pointer transition-colors duration-state-change">
              <span id="step-badge-2" class="w-7 h-7 rounded-full bg-light-surface-container text-light-on-surface-variant flex items-center justify-center shrink-0 font-label text-label-md tabular-nums">2</span>
              <span class="flex flex-col min-w-0">
                <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Booths</span>
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant truncate">Price &amp; date</span>
              </span>
            </button>
          </li>
          <li>
            <button id="step-tab-3" type="button" onclick="goToStep(3)" class="w-full flex items-center gap-2.5 p-2 rounded-md hover:bg-light-surface-container-low text-left cursor-pointer transition-colors duration-state-change">
              <span id="step-badge-3" class="w-7 h-7 rounded-full bg-light-surface-container text-light-on-surface-variant flex items-center justify-center shrink-0 font-label text-label-md tabular-nums">3</span>
              <span class="flex flex-col min-w-0">
                <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Protection</span>
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant truncate">Bond &amp; window</span>
              </span>
            </button>
          </li>
          <li>
            <button id="step-tab-4" type="button" onclick="goToStep(4)" class="w-full flex items-center gap-2.5 p-2 rounded-md hover:bg-light-surface-container-low text-left cursor-pointer transition-colors duration-state-change">
              <span id="step-badge-4" class="w-7 h-7 rounded-full bg-light-surface-container text-light-on-surface-variant flex items-center justify-center shrink-0 font-label text-label-md tabular-nums">4</span>
              <span class="flex flex-col min-w-0">
                <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Review &amp; sign</span>
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant truncate">Stake &amp; publish</span>
              </span>
            </button>
          </li>
        </ol>
      </nav>

      <!-- Two-Column Form & Live Preview -->
      <div class="grid grid-cols-1 lg:grid-cols-12 gap-gutter-xl items-start">

        <!-- Left Column: Multi-Step Form -->
        <div class="lg:col-span-7 bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg md:p-gutter-xl shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)]">

          <!-- STEP 1: Event Details -->
          <section id="step-panel-1" aria-labelledby="step-1-heading" class="flex flex-col gap-gutter-lg">
            <div class="flex flex-col gap-1">
              <h2 id="step-1-heading" data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary">Step 1: Event details</h2>
              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Help local vendors understand what your market is about and where it takes place.</p>
            </div>

            <div class="flex flex-col gap-gutter-md">
              <div class="flex flex-col gap-1.5">
                <label for="input-title" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Event title</label>
                <input id="input-title" type="text" value="Ballard Winter Makers Market" oninput="syncPreview()" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md text-light-on-surface focus:border-light-primary focus:ring-1 focus:ring-light-primary">
              </div>

              <div class="flex flex-col gap-1.5">
                <label for="input-description" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Description</label>
                <textarea id="input-description" rows="3" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md text-light-on-surface focus:border-light-primary focus:ring-1 focus:ring-light-primary">A curated outdoor Sunday market featuring independent ceramics, textiles, small-batch bakery goods, and local makers.</textarea>
              </div>

              <div class="grid grid-cols-1 sm:grid-cols-2 gap-gutter-md">
                <div class="flex flex-col gap-1.5">
                  <label for="input-location" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Location</label>
                  <input id="input-location" type="text" value="Ballard Commons, Seattle" oninput="syncPreview()" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md text-light-on-surface focus:border-light-primary focus:ring-1 focus:ring-light-primary">
                </div>

                <div class="flex flex-col gap-1.5">
                  <label for="input-category" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Category</label>
                  <select id="input-category" onchange="syncPreview()" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md text-light-on-surface focus:border-light-primary focus:ring-1 focus:ring-light-primary">
                    <option value="Makers &amp; Craft" selected>Makers &amp; Craft</option>
                    <option value="Vintage &amp; Vinyl">Vintage &amp; Vinyl</option>
                    <option value="Food &amp; Drink">Food &amp; Drink</option>
                    <option value="Ceramics &amp; Art">Ceramics &amp; Art</option>
                    <option value="Holiday Market">Holiday Market</option>
                  </select>
                </div>
              </div>

              <!-- Image Upload -->
              <div class="flex flex-col gap-1.5">
                <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Cover photo</span>
                <div class="rounded-md border border-dashed border-light-outline-variant bg-light-surface-container-low p-gutter-lg flex flex-col sm:flex-row items-center justify-between gap-gutter-md">
                  <div class="flex items-center gap-gutter-md">
                    <img src="/images/event-1.webp" alt="Uploaded market cover preview" class="w-16 h-16 rounded object-cover border border-light-outline-variant/60 shrink-0">
                    <div class="flex flex-col gap-0.5">
                      <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary">market_makers.jpg</span>
                      <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">JPG or PNG up to 5 MB · 16:9 recommended</span>
                    </div>
                  </div>
                  <label class="px-gutter-md py-2 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-md hover:bg-light-surface-container transition-colors duration-state-change cursor-pointer shrink-0">
                    <span data-design-text-token="label-md">Replace photo</span>
                    <input type="file" accept="image/*" class="sr-only">
                  </label>
                </div>
              </div>
            </div>

            <div class="pt-gutter-md border-t border-light-outline-variant/40 flex items-center justify-end">
              <button type="button" onclick="goToStep(2)" class="inline-flex items-center gap-gutter-sm px-gutter-xl py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Continue to booths</span>
                <span class="material-symbols-outlined text-title-md" aria-hidden="true">arrow_forward</span>
              </button>
            </div>
          </section>

          <!-- STEP 2: Booths & Schedule -->
          <section id="step-panel-2" hidden aria-labelledby="step-2-heading" class="flex flex-col gap-gutter-lg">
            <div class="flex flex-col gap-1">
              <h2 id="step-2-heading" data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary">Step 2: Booths &amp; schedule</h2>
              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Set your booth price in USDC, total booth capacity, and market date.</p>
            </div>

            <div class="grid grid-cols-1 sm:grid-cols-2 gap-gutter-md">
              <div class="flex flex-col gap-1.5">
                <label for="input-price" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Booth price (USDC)</label>
                <div class="relative">
                  <input id="input-price" type="number" step="0.01" min="1" value="120.00" oninput="syncPreview()" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant pl-gutter-md pr-16 py-2.5 font-body text-body-md text-light-on-surface tabular-nums focus:border-light-primary focus:ring-1 focus:ring-light-primary">
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant absolute right-3 top-1/2 -translate-y-1/2">USDC</span>
                </div>
              </div>

              <div class="flex flex-col gap-1.5">
                <label for="input-booths" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Number of booths</label>
                <input id="input-booths" type="number" min="1" value="12" oninput="syncPreview()" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md text-light-on-surface tabular-nums focus:border-light-primary focus:ring-1 focus:ring-light-primary">
              </div>

              <div class="flex flex-col gap-1.5">
                <label for="input-date" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Event date</label>
                <input id="input-date" type="date" value="2026-12-20" onchange="syncPreview()" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md text-light-on-surface focus:border-light-primary focus:ring-1 focus:ring-light-primary">
              </div>

              <div class="flex flex-col gap-1.5">
                <label for="input-time" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Start time</label>
                <input id="input-time" type="time" value="10:00" onchange="syncPreview()" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md text-light-on-surface focus:border-light-primary focus:ring-1 focus:ring-light-primary">
              </div>
            </div>

            <div class="rounded-md bg-light-surface-container-low p-gutter-md flex items-center justify-between gap-gutter-sm">
              <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Maximum escrow if all booths sell</span>
              <span id="calc-max-escrow" data-design-text-token="title-md" class="font-headline text-title-md text-light-primary tabular-nums">1,440.00 USDC</span>
            </div>

            <div class="pt-gutter-md border-t border-light-outline-variant/40 flex items-center justify-between gap-gutter-sm">
              <button type="button" onclick="goToStep(1)" class="px-gutter-lg py-2.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Back</span>
              </button>
              <button type="button" onclick="goToStep(3)" class="inline-flex items-center gap-gutter-sm px-gutter-xl py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Continue to protection</span>
                <span class="material-symbols-outlined text-title-md" aria-hidden="true">arrow_forward</span>
              </button>
            </div>
          </section>

          <!-- STEP 3: Vendor Protection & Bond -->
          <section id="step-panel-3" hidden aria-labelledby="step-3-heading" class="flex flex-col gap-gutter-lg">
            <div class="flex flex-col gap-1">
              <h2 id="step-3-heading" data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary">Step 3: Protection &amp; bond</h2>
              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Choose how long vendors have to raise a dispute after the event, and set your staked bond.</p>
            </div>

            <div class="flex flex-col gap-gutter-md">
              <div class="flex flex-col gap-1.5">
                <label for="input-window" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Post-event dispute window</label>
                <select id="input-window" onchange="syncPreview()" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md text-light-on-surface focus:border-light-primary focus:ring-1 focus:ring-light-primary">
                  <option value="24 hours">24 hours after event ends</option>
                  <option value="48 hours" selected>48 hours after event ends (Recommended)</option>
                  <option value="72 hours">72 hours after event ends</option>
                </select>
              </div>

              <div class="flex flex-col gap-1.5">
                <label for="input-bond" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Organiser bond amount (USDC)</label>
                <div class="relative">
                  <input id="input-bond" type="number" step="10" min="200" value="250.00" oninput="syncPreview()" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant pl-gutter-md pr-16 py-2.5 font-body text-body-md text-light-on-surface tabular-nums focus:border-light-primary focus:ring-1 focus:ring-light-primary">
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant absolute right-3 top-1/2 -translate-y-1/2">USDC</span>
                </div>
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Suggested minimum: 200.00 USDC</span>
              </div>

              <div class="rounded-md bg-light-surface-container-low border border-light-outline-variant/60 p-gutter-md flex items-start gap-gutter-md">
                <div class="w-10 h-10 rounded-full bg-status-released-bg text-status-released-text flex items-center justify-center shrink-0">
                  <span class="material-symbols-outlined text-title-md" aria-hidden="true">shield</span>
                </div>
                <div class="flex flex-col gap-1">
                  <p data-design-text-token="title-md" class="font-headline text-title-md text-light-primary">Larger bonds build stronger vendor trust</p>
                  <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Vendors see your staked bond before booking. A larger bond signals commitment, fills booths faster, and is returned to you in full once the event completes.</p>
                </div>
              </div>
            </div>

            <div class="pt-gutter-md border-t border-light-outline-variant/40 flex items-center justify-between gap-gutter-sm">
              <button type="button" onclick="goToStep(2)" class="px-gutter-lg py-2.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Back</span>
              </button>
              <button type="button" onclick="goToStep(4)" class="inline-flex items-center gap-gutter-sm px-gutter-xl py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Continue to review</span>
                <span class="material-symbols-outlined text-title-md" aria-hidden="true">arrow_forward</span>
              </button>
            </div>
          </section>

          <!-- STEP 4: Review & Sign -->
          <section id="step-panel-4" hidden aria-labelledby="step-4-heading" class="flex flex-col gap-gutter-lg">
            <div class="flex flex-col gap-1">
              <h2 id="step-4-heading" data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary">Step 4: Review &amp; sign</h2>
              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Confirm your event terms and stake your bond into the BoothVault escrow contract.</p>
            </div>

            <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
              <div class="flex items-center justify-between gap-gutter-sm">
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Event</span>
                <span id="review-title" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Ballard Winter Makers Market</span>
              </div>
              <div class="flex items-center justify-between gap-gutter-sm">
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Schedule</span>
                <span id="review-date" data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface">Dec 20, 2026 at 10:00 AM</span>
              </div>
              <div class="flex items-center justify-between gap-gutter-sm">
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Booths &amp; price</span>
                <span id="review-booths" data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface tabular-nums">12 booths · 120.00 USDC each</span>
              </div>
              <div class="flex items-center justify-between gap-gutter-sm">
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Dispute window</span>
                <span id="review-window" data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface">48 hours</span>
              </div>
              <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
                <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Bond to stake now</span>
                <span id="review-bond" data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">250.00 USDC</span>
              </div>
            </div>

            <div class="pt-gutter-md border-t border-light-outline-variant/40 flex items-center justify-between gap-gutter-sm">
              <button type="button" onclick="goToStep(3)" class="px-gutter-lg py-2.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Back</span>
              </button>
              <button id="publish-btn" type="button" onclick="publishEvent()" class="inline-flex items-center gap-gutter-sm px-gutter-xl py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span class="material-symbols-outlined text-title-md" aria-hidden="true">verified</span>
                <span data-design-text-token="label-lg">Stake bond and publish</span>
              </button>
            </div>
          </section>

        </div>

        <!-- Right Column: Live Summary Card -->
        <aside aria-labelledby="live-summary-heading" class="lg:col-span-5 bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg overflow-hidden shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col">
          <div class="relative h-44 bg-light-surface-container">
            <img src="/images/event-1.webp" alt="Ballard Winter Makers Market preview" class="w-full h-full object-cover">
            <span id="preview-category" data-design-text-token="label-md" class="font-label text-label-md px-3 py-1 rounded-full bg-light-surface-container-lowest text-light-primary shadow-sm absolute top-gutter-md left-gutter-md">Makers &amp; Craft</span>
          </div>

          <div class="p-gutter-lg flex flex-col gap-gutter-md">
            <div class="flex flex-col gap-1">
              <h2 id="live-summary-heading" data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">Ballard Winter Makers Market</h2>
              <p id="preview-meta" data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Dec 20, 2026 · Ballard Commons, Seattle</p>
            </div>

            <div class="rounded-md bg-light-surface-container-low p-gutter-md flex items-center justify-between gap-gutter-sm">
              <div class="flex flex-col gap-0.5">
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Booth fee</span>
                <span id="preview-price" data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">120.00 USDC</span>
              </div>
              <div class="flex flex-col items-end gap-0.5">
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Capacity</span>
                <span id="preview-booths" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary tabular-nums">12 booths</span>
              </div>
            </div>

            <div class="pt-gutter-sm border-t border-light-outline-variant/40 flex items-center justify-between gap-gutter-sm flex-wrap">
              <span data-component-id="badge-trust-trusted" data-component-type="badge" data-component-variant="trust" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-status-released-bg text-status-released-text">
                <span class="material-symbols-outlined text-body-md" aria-hidden="true">shield</span>
                <span data-design-text-token="label-md" class="font-label text-label-md">Trusted</span>
              </span>
              <span id="preview-bond" data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant tabular-nums">Bond: 250.00 USDC</span>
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
