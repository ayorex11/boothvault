<!-- Ported from Stitch: boothvault_marketplace -->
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
          <router-link to="/marketplace" aria-current="page" data-design-text-token="label-lg" class="font-label text-label-lg text-accent border-b-2 border-accent pb-1 transition-colors duration-state-change">Marketplace</router-link>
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
          <router-link to="/marketplace" aria-current="page" data-design-text-token="label-lg" class="py-2 font-label text-label-lg text-accent">Marketplace</router-link>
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

    <main id="top" class="flex-1 max-w-7xl w-full mx-auto px-5 md:px-page-x py-section-sm md:py-12 flex flex-col gap-gutter-xl">

      <!-- Page Header & Info Banner -->
      <section aria-labelledby="marketplace-heading" class="flex flex-col gap-gutter-lg">
        <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-gutter-md">
          <div class="flex flex-col gap-gutter-xs">
            <h1 id="marketplace-heading" data-design-text-token="headline-lg" class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary text-balance">Resale marketplace</h1>
            <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant max-w-prose">Claim confirmed booth reservations from vendors who can no longer attend—at or below the 150% price cap.</p>
          </div>

          <button type="button" onclick="openListModal()" class="inline-flex items-center justify-center gap-gutter-sm px-gutter-lg py-2.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer shrink-0">
            <span class="material-symbols-outlined text-title-md" aria-hidden="true">sell</span>
            <span data-design-text-token="label-lg">List my booking</span>
          </button>
        </div>

        <!-- Info Banner -->
        <div role="note" class="rounded-lg bg-status-held-bg border border-status-held-text/20 px-gutter-lg py-gutter-md flex items-start sm:items-center gap-gutter-md">
          <span class="material-symbols-outlined text-title-lg text-status-held-text shrink-0 mt-0.5 sm:mt-0" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">info</span>
          <p data-design-text-token="body-md" class="font-body text-body-md text-status-held-text text-pretty">
            You take over this booking and its refund rights. Refunds are paid at the original price.
          </p>
        </div>
      </section>

      <!-- Resale Listings Grid -->
      <section aria-label="Listed booth reservations">
        <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-gutter-lg items-stretch">

          <!-- Listing 1: Eastside Street Food Fair (Premium) -->
          <article data-component-id="card-resale" data-component-type="card" data-component-variant="action" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col justify-between gap-gutter-lg h-full">
            <div class="flex flex-col gap-gutter-md">
              <header class="flex items-start justify-between gap-gutter-sm">
                <div class="flex flex-col gap-1">
                  <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary text-balance">Eastside Street Food Fair</h2>
                  <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Oct 24, 2026 · Booth #09 (Covered)</p>
                </div>
                <span data-component-id="badge-status-resale" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-status-resale-bg text-status-resale-text font-label text-label-sm shrink-0">
                  <span data-design-text-token="label-sm">Resale</span>
                </span>
              </header>

              <!-- Face Value vs Asking Price -->
              <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
                <div class="flex items-center justify-between gap-gutter-sm">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Face value</span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant tabular-nums">240.00 USDC</span>
                </div>
                <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
                  <div class="flex items-center gap-1.5">
                    <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-primary font-semibold">Asking price</span>
                    <span class="px-2 py-0.5 rounded-full bg-status-disputed-bg text-status-disputed-text font-label text-label-sm">
                      <span data-design-text-token="label-sm">Premium</span>
                    </span>
                  </div>
                  <span data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">280.00 USDC</span>
                </div>
              </div>

              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">5% royalty goes to the organiser</p>
            </div>

            <footer>
              <button type="button" class="w-full inline-flex items-center justify-center px-gutter-md py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Buy booth</span>
              </button>
            </footer>
          </article>

          <!-- Listing 2: Ballard Ceramics Pop-Up (Face Value) -->
          <article data-component-id="card-resale" data-component-type="card" data-component-variant="action" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col justify-between gap-gutter-lg h-full">
            <div class="flex flex-col gap-gutter-md">
              <header class="flex items-start justify-between gap-gutter-sm">
                <div class="flex flex-col gap-1">
                  <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary text-balance">Ballard Ceramics Pop-Up</h2>
                  <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Nov 1, 2026 · Booth #07 (Indoor)</p>
                </div>
                <span data-component-id="badge-status-resale" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-status-resale-bg text-status-resale-text font-label text-label-sm shrink-0">
                  <span data-design-text-token="label-sm">Resale</span>
                </span>
              </header>

              <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
                <div class="flex items-center justify-between gap-gutter-sm">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Face value</span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant tabular-nums">145.00 USDC</span>
                </div>
                <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-primary font-semibold">Asking price</span>
                  <span data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">145.00 USDC</span>
                </div>
              </div>

              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">5% royalty goes to the organiser</p>
            </div>

            <footer>
              <button type="button" class="w-full inline-flex items-center justify-center px-gutter-md py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Buy booth</span>
              </button>
            </footer>
          </article>

          <!-- Listing 3: Portland Sunday Makers Market (Premium) -->
          <article data-component-id="card-resale" data-component-type="card" data-component-variant="action" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col justify-between gap-gutter-lg h-full">
            <div class="flex flex-col gap-gutter-md">
              <header class="flex items-start justify-between gap-gutter-sm">
                <div class="flex flex-col gap-1">
                  <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary text-balance">Portland Sunday Makers</h2>
                  <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Oct 18, 2026 · Booth #03 (Corner)</p>
                </div>
                <span data-component-id="badge-status-resale" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-status-resale-bg text-status-resale-text font-label text-label-sm shrink-0">
                  <span data-design-text-token="label-sm">Resale</span>
                </span>
              </header>

              <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
                <div class="flex items-center justify-between gap-gutter-sm">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Face value</span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant tabular-nums">10.00 USDC</span>
                </div>
                <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
                  <div class="flex items-center gap-1.5">
                    <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-primary font-semibold">Asking price</span>
                    <span class="px-2 py-0.5 rounded-full bg-status-disputed-bg text-status-disputed-text font-label text-label-sm">
                      <span data-design-text-token="label-sm">Premium</span>
                    </span>
                  </div>
                  <span data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">12.50 USDC</span>
                </div>
              </div>

              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">5% royalty goes to the organiser</p>
            </div>

            <footer>
              <button type="button" class="w-full inline-flex items-center justify-center px-gutter-md py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Buy booth</span>
              </button>
            </footer>
          </article>

          <!-- Listing 4: Fremont Vintage & Vinyl (Face Value) -->
          <article data-component-id="card-resale" data-component-type="card" data-component-variant="action" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col justify-between gap-gutter-lg h-full">
            <div class="flex flex-col gap-gutter-md">
              <header class="flex items-start justify-between gap-gutter-sm">
                <div class="flex flex-col gap-1">
                  <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary text-balance">Fremont Vintage &amp; Vinyl</h2>
                  <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Nov 7, 2026 · Booth #11 (Standard)</p>
                </div>
                <span data-component-id="badge-status-resale" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-status-resale-bg text-status-resale-text font-label text-label-sm shrink-0">
                  <span data-design-text-token="label-sm">Resale</span>
                </span>
              </header>

              <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
                <div class="flex items-center justify-between gap-gutter-sm">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Face value</span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant tabular-nums">95.00 USDC</span>
                </div>
                <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-primary font-semibold">Asking price</span>
                  <span data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">95.00 USDC</span>
                </div>
              </div>

              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">5% royalty goes to the organiser</p>
            </div>

            <footer>
              <button type="button" class="w-full inline-flex items-center justify-center px-gutter-md py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Buy booth</span>
              </button>
            </footer>
          </article>

          <!-- Listing 5: Silverlake Holiday Bazaar (Premium) -->
          <article data-component-id="card-resale" data-component-type="card" data-component-variant="action" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col justify-between gap-gutter-lg h-full">
            <div class="flex flex-col gap-gutter-md">
              <header class="flex items-start justify-between gap-gutter-sm">
                <div class="flex flex-col gap-1">
                  <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary text-balance">Silverlake Holiday Bazaar</h2>
                  <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Nov 14, 2026 · Booth #18 (Main aisle)</p>
                </div>
                <span data-component-id="badge-status-resale" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-status-resale-bg text-status-resale-text font-label text-label-sm shrink-0">
                  <span data-design-text-token="label-sm">Resale</span>
                </span>
              </header>

              <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
                <div class="flex items-center justify-between gap-gutter-sm">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Face value</span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant tabular-nums">310.00 USDC</span>
                </div>
                <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
                  <div class="flex items-center gap-1.5">
                    <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-primary font-semibold">Asking price</span>
                    <span class="px-2 py-0.5 rounded-full bg-status-disputed-bg text-status-disputed-text font-label text-label-sm">
                      <span data-design-text-token="label-sm">Premium</span>
                    </span>
                  </div>
                  <span data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">390.00 USDC</span>
                </div>
              </div>

              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">5% royalty goes to the organiser</p>
            </div>

            <footer>
              <button type="button" class="w-full inline-flex items-center justify-center px-gutter-md py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Buy booth</span>
              </button>
            </footer>
          </article>

          <!-- Listing 6: Oakwood Bake & Jam (Face Value) -->
          <article data-component-id="card-resale" data-component-type="card" data-component-variant="action" class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-lg shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col justify-between gap-gutter-lg h-full">
            <div class="flex flex-col gap-gutter-md">
              <header class="flex items-start justify-between gap-gutter-sm">
                <div class="flex flex-col gap-1">
                  <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary text-balance">Oakwood Bake &amp; Jam</h2>
                  <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Nov 21, 2026 · Booth #02 (Pavilion)</p>
                </div>
                <span data-component-id="badge-status-resale" data-component-type="badge" data-component-variant="status" role="status" class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-status-resale-bg text-status-resale-text font-label text-label-sm shrink-0">
                  <span data-design-text-token="label-sm">Resale</span>
                </span>
              </header>

              <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
                <div class="flex items-center justify-between gap-gutter-sm">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Face value</span>
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant tabular-nums">75.00 USDC</span>
                </div>
                <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
                  <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-primary font-semibold">Asking price</span>
                  <span data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">75.00 USDC</span>
                </div>
              </div>

              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">5% royalty goes to the organiser</p>
            </div>

            <footer>
              <button type="button" class="w-full inline-flex items-center justify-center px-gutter-md py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Buy booth</span>
              </button>
            </footer>
          </article>

        </div>
      </section>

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

  <!-- Interactive List Booking Modal (hidden by default; opens on "List my booking") -->
  <div id="list-modal" hidden role="dialog" aria-modal="true" aria-labelledby="list-modal-title" class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-light-scrim/55">
    <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg max-w-md w-full p-gutter-xl shadow-[0_24px_48px_-12px_rgba(0,17,42,0.22)] flex flex-col gap-gutter-lg">
      <div class="flex items-start justify-between gap-gutter-md">
        <div class="flex flex-col gap-1">
          <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant uppercase tracking-wider">Resale listing</span>
          <h2 id="list-modal-title" data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary">List your booking</h2>
        </div>
        <button type="button" onclick="closeListModal()" aria-label="Close modal" class="inline-flex items-center justify-center w-9 h-9 rounded-full bg-light-surface-container-low text-light-on-surface-variant hover:bg-light-surface-container cursor-pointer">
          <span class="material-symbols-outlined text-title-lg" aria-hidden="true">close</span>
        </button>
      </div>

      <div class="rounded-md bg-light-surface-container-low p-gutter-md flex items-center justify-between gap-gutter-sm">
        <div class="flex flex-col">
          <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Portland Sunday Makers</span>
          <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Oct 18, 2026 · Booth #12</span>
        </div>
        <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant tabular-nums">Face: 10.00 USDC</span>
      </div>

      <div class="flex flex-col gap-1.5">
        <div class="flex items-center justify-between gap-gutter-sm">
          <label for="resale-price-input" data-design-text-token="label-md" class="font-label text-label-md text-light-primary">Asking price (USDC)</label>
          <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant tabular-nums">max 15.00 USDC</span>
        </div>
        <input id="resale-price-input" type="number" min="1" max="15" step="0.50" value="12.00" oninput="updatePayout()" class="w-full px-gutter-md py-2.5 rounded bg-light-surface-container-lowest border border-light-outline-variant font-mono text-mono-sm text-light-primary tabular-nums focus:border-light-primary focus:ring-1 focus:ring-light-primary">
      </div>

      <div class="rounded-md bg-light-surface-container-low border border-light-outline-variant/50 p-gutter-md flex flex-col gap-gutter-sm">
        <div class="flex items-center justify-between gap-gutter-sm">
          <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Asking price</span>
          <span id="calc-ask" data-design-text-token="label-md" class="font-label text-label-md text-light-primary tabular-nums">12.00 USDC</span>
        </div>
        <div class="flex items-center justify-between gap-gutter-sm">
          <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Organiser royalty (5%)</span>
          <span id="calc-royalty" data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant tabular-nums">-0.60 USDC</span>
        </div>
        <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
          <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">You receive</span>
          <span id="calc-net" data-design-text-token="title-lg" class="font-headline text-title-lg text-status-released-text tabular-nums">11.40 USDC</span>
        </div>
      </div>

      <div class="grid grid-cols-2 gap-gutter-md">
        <button type="button" onclick="closeListModal()" class="px-gutter-md py-3 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low cursor-pointer">
          <span data-design-text-token="label-lg">Cancel</span>
        </button>
        <button type="button" onclick="closeListModal()" class="px-gutter-md py-3 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary cursor-pointer">
          <span data-design-text-token="label-lg">Confirm listing</span>
        </button>
      </div>
    </div>
  </div>
</template>
