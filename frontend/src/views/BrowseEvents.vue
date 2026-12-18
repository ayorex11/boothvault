<!-- Ported from Stitch: boothvault_browse_events -->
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

    <main id="top" class="flex-1 max-w-7xl w-full mx-auto px-5 md:px-page-x py-section-sm md:py-12 flex flex-col gap-gutter-xl">

      <!-- Page Heading & Search + Filter Bar -->
      <section aria-labelledby="browse-heading" class="flex flex-col gap-gutter-lg">
        <div class="flex flex-col md:flex-row md:items-end justify-between gap-gutter-md">
          <div class="flex flex-col gap-gutter-xs">
            <h1 id="browse-heading" data-design-text-token="headline-lg" class="font-headline text-headline-lg-mobile md:text-headline-lg text-light-primary text-balance">Browse events</h1>
            <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant max-w-prose">Reserve a booth with protected USDC escrow and verified organiser cancellation bonds.</p>
          </div>
          <span id="results-count" data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant tabular-nums shrink-0">Showing 6 upcoming markets</span>
        </div>

        <!-- Search & Filter Controls -->
        <div class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-md md:p-gutter-lg shadow-[0_4px_16px_-4px_rgba(0,17,42,0.04)] flex flex-col gap-gutter-md">
          <!-- Search Input -->
          <div class="relative">
            <label for="event-search" class="sr-only">Search events</label>
            <span class="material-symbols-outlined text-title-lg text-light-on-surface-variant absolute left-3.5 top-1/2 -translate-y-1/2 pointer-events-none" aria-hidden="true">search</span>
            <input id="event-search" type="search" oninput="filterEvents()" placeholder="Search by market name, city, or category..." class="w-full pl-11 pr-4 py-3 rounded bg-light-surface-container-low border border-light-outline-variant/70 font-body text-body-md text-light-primary placeholder:text-light-on-surface-variant focus:border-light-primary focus:ring-1 focus:ring-light-primary focus:bg-light-surface-container-lowest transition-colors duration-state-change">
          </div>

          <!-- Filter Chips Row -->
          <div class="flex flex-wrap items-center gap-gutter-sm">
            <!-- Category Filter -->
            <div class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-light-surface-container-low border border-light-outline-variant/70">
              <span class="material-symbols-outlined text-body-md text-light-on-surface-variant" aria-hidden="true">category</span>
              <label for="filter-category" class="sr-only">Category</label>
              <select id="filter-category" onchange="filterEvents()" class="bg-transparent border-0 p-0 pr-5 font-label text-label-md text-light-primary focus:ring-0 cursor-pointer">
                <option value="all">All categories</option>
                <option value="makers">Makers &amp; Craft</option>
                <option value="food">Food &amp; Drink</option>
                <option value="art">Art &amp; Ceramics</option>
                <option value="vintage">Vintage &amp; Apparel</option>
              </select>
            </div>

            <!-- Date Filter -->
            <div class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-light-surface-container-low border border-light-outline-variant/70">
              <span class="material-symbols-outlined text-body-md text-light-on-surface-variant" aria-hidden="true">calendar_today</span>
              <label for="filter-date" class="sr-only">Date</label>
              <select id="filter-date" onchange="filterEvents()" class="bg-transparent border-0 p-0 pr-5 font-label text-label-md text-light-primary focus:ring-0 cursor-pointer">
                <option value="all">Any date</option>
                <option value="oct">October 2026</option>
                <option value="nov">November 2026</option>
              </select>
            </div>

            <!-- Price Range Filter -->
            <div class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-light-surface-container-low border border-light-outline-variant/70">
              <span class="material-symbols-outlined text-body-md text-light-on-surface-variant" aria-hidden="true">payments</span>
              <label for="filter-price" class="sr-only">Price range</label>
              <select id="filter-price" onchange="filterEvents()" class="bg-transparent border-0 p-0 pr-5 font-label text-label-md text-light-primary focus:ring-0 cursor-pointer">
                <option value="all">Any price</option>
                <option value="under150">Under 150.00 USDC</option>
                <option value="150plus">150.00+ USDC</option>
              </select>
            </div>

            <!-- COMPONENT: chip-with-icon (Trusted organisers only) -->
            <button id="trusted-only-chip" data-component-id="chip-with-icon" data-component-type="chip" data-component-variant="filter" type="button" aria-pressed="false" onclick="toggleTrustedOnly()" class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-light-surface-container-lowest border border-light-outline-variant text-light-primary font-label text-label-md hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
              <span id="trusted-chip-icon" class="material-symbols-outlined text-body-md text-status-released-text" aria-hidden="true">verified_user</span>
              <span data-design-text-token="label-md">Trusted organisers only</span>
            </button>
          </div>
        </div>
      </section>

      <!-- Event Cards Grid -->
      <section aria-label="Upcoming events">
        <div id="events-grid" class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-gutter-lg items-stretch">

          <!-- Event Card 1: Portland Sunday Makers Market -->
          <article data-component-id="card-event" data-component-type="card" data-component-variant="action" data-title="Portland Sunday Makers Market Hawthorne Blvd Portland OR" data-category="makers" data-month="oct" data-price="185" data-trusted="true" class="event-card bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg overflow-hidden shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col justify-between h-full">
            <div>
              <div class="relative h-48 bg-light-surface-container">
                <img src="/images/event-1.webp" alt="Portland Sunday Makers Market outdoor vendor booths" class="w-full h-48 object-cover">
              </div>

              <div class="p-gutter-lg flex flex-col gap-gutter-md">
                <div class="flex items-start justify-between gap-gutter-sm">
                  <div class="flex flex-col gap-1">
                    <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary text-balance">Portland Sunday Makers Market</h2>
                    <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Oct 18, 2026 · Hawthorne Blvd, Portland</p>
                  </div>
                  <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary tabular-nums shrink-0">185.00 USDC</span>
                </div>

                <!-- Booth availability + progress bar -->
                <div class="flex flex-col gap-1.5">
                  <div class="flex items-center justify-between gap-gutter-sm">
                    <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary tabular-nums">3 of 10 booths left</span>
                    <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant tabular-nums">70% booked</span>
                  </div>
                  <div class="w-full h-2 rounded-full bg-light-surface-container-high overflow-hidden" role="progressbar" aria-valuenow="70" aria-valuemin="0" aria-valuemax="100" aria-label="Booth availability">
                    <div class="h-full rounded-full bg-accent w-[70%]"></div>
                  </div>
                </div>

                <!-- Organiser Trust Badge + Bond -->
                <div class="pt-gutter-sm border-t border-light-outline-variant/40 flex flex-col gap-1.5">
                  <div class="flex flex-wrap items-center justify-between gap-gutter-xs">
                    <span class="inline-flex items-center gap-1 text-status-released-text font-label text-label-md">
                      <span class="material-symbols-outlined text-title-md" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">verified_user</span>
                      <span data-design-text-token="label-md">Verified</span>
                    </span>
                    <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary tabular-nums">Bond: 500.00 USDC</span>
                  </div>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant tabular-nums">24 completed · 0 cancelled · 0 disputes</span>
                </div>
              </div>
            </div>

            <footer class="px-gutter-lg pb-gutter-lg">
              <button type="button" class="w-full inline-flex items-center justify-center px-gutter-md py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Select booth</span>
              </button>
            </footer>
          </article>

          <!-- Event Card 2 (SOLD OUT VARIANT): Eastside Street Food & Harvest Fair -->
          <article data-component-id="card-event" data-component-type="card" data-component-variant="action" data-title="Eastside Street Food Harvest Fair Burnside Plaza Portland OR" data-category="food" data-month="oct" data-price="240" data-trusted="true" class="event-card bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg overflow-hidden shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col justify-between h-full">
            <div>
              <div class="relative h-48 bg-light-surface-container">
                <img src="/images/event-2.webp" alt="Eastside Street Food and Harvest Fair vendor stalls" class="w-full h-48 object-cover">
                <div class="absolute inset-0 bg-light-primary/55 flex items-center justify-center">
                  <span class="px-4 py-1.5 rounded-full bg-light-surface-container-lowest text-light-primary font-label text-label-lg shadow-sm">
                    <span data-design-text-token="label-lg">Sold out</span>
                  </span>
                </div>
              </div>

              <div class="p-gutter-lg flex flex-col gap-gutter-md">
                <div class="flex items-start justify-between gap-gutter-sm">
                  <div class="flex flex-col gap-1">
                    <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary text-balance">Eastside Street Food Fair</h2>
                    <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Oct 24, 2026 · Burnside Plaza, Portland</p>
                  </div>
                  <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary tabular-nums shrink-0">240.00 USDC</span>
                </div>

                <!-- Booth availability + progress bar -->
                <div class="flex flex-col gap-1.5">
                  <div class="flex items-center justify-between gap-gutter-sm">
                    <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant tabular-nums">0 of 12 booths left</span>
                    <span data-design-text-token="label-sm" class="font-label text-label-sm text-status-resale-text tabular-nums">2 resale spots</span>
                  </div>
                  <div class="w-full h-2 rounded-full bg-light-surface-container-high overflow-hidden" role="progressbar" aria-valuenow="100" aria-valuemin="0" aria-valuemax="100" aria-label="Booth availability">
                    <div class="h-full rounded-full bg-light-primary w-full"></div>
                  </div>
                </div>

                <!-- Organiser Trust Badge + Bond -->
                <div class="pt-gutter-sm border-t border-light-outline-variant/40 flex flex-col gap-1.5">
                  <div class="flex flex-wrap items-center justify-between gap-gutter-xs">
                    <span class="inline-flex items-center gap-1 text-status-released-text font-label text-label-md">
                      <span class="material-symbols-outlined text-title-md" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">verified_user</span>
                      <span data-design-text-token="label-md">Verified</span>
                    </span>
                    <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary tabular-nums">Bond: 600.00 USDC</span>
                  </div>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant tabular-nums">19 completed · 0 cancelled · 0 disputes</span>
                </div>
              </div>
            </div>

            <footer class="px-gutter-lg pb-gutter-lg">
              <a href="#marketplace" class="w-full inline-flex items-center justify-center gap-1.5 px-gutter-md py-2.5 rounded bg-status-resale-bg text-status-resale-text font-label text-label-lg hover:bg-light-surface-container transition-colors duration-state-change">
                <span data-design-text-token="label-lg">See resale booths</span>
                <span class="material-symbols-outlined text-title-md" aria-hidden="true">arrow_forward</span>
              </a>
            </footer>
          </article>

          <!-- Event Card 3: Ballard Ceramics & Print Pop-Up -->
          <article data-component-id="card-event" data-component-type="card" data-component-variant="action" data-title="Ballard Ceramics Print Pop-Up Ballard Commons Seattle WA" data-category="art" data-month="nov" data-price="145" data-trusted="true" class="event-card bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg overflow-hidden shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col justify-between h-full">
            <div>
              <div class="relative h-48 bg-light-surface-container">
                <img src="/images/event-3.webp" alt="Ballard Ceramics and Print Pop-Up display tables" class="w-full h-48 object-cover">
              </div>

              <div class="p-gutter-lg flex flex-col gap-gutter-md">
                <div class="flex items-start justify-between gap-gutter-sm">
                  <div class="flex flex-col gap-1">
                    <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary text-balance">Ballard Ceramics Pop-Up</h2>
                    <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Nov 1, 2026 · Ballard Commons, Seattle</p>
                  </div>
                  <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary tabular-nums shrink-0">145.00 USDC</span>
                </div>

                <!-- Booth availability + progress bar -->
                <div class="flex flex-col gap-1.5">
                  <div class="flex items-center justify-between gap-gutter-sm">
                    <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary tabular-nums">5 of 8 booths left</span>
                    <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant tabular-nums">38% booked</span>
                  </div>
                  <div class="w-full h-2 rounded-full bg-light-surface-container-high overflow-hidden" role="progressbar" aria-valuenow="38" aria-valuemin="0" aria-valuemax="100" aria-label="Booth availability">
                    <div class="h-full rounded-full bg-accent w-[38%]"></div>
                  </div>
                </div>

                <!-- Organiser Trust Badge + Bond -->
                <div class="pt-gutter-sm border-t border-light-outline-variant/40 flex flex-col gap-1.5">
                  <div class="flex flex-wrap items-center justify-between gap-gutter-xs">
                    <span class="inline-flex items-center gap-1 text-status-held-text font-label text-label-md">
                      <span class="material-symbols-outlined text-title-md" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">shield</span>
                      <span data-design-text-token="label-md">Trusted</span>
                    </span>
                    <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary tabular-nums">Bond: 250.00 USDC</span>
                  </div>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant tabular-nums">11 completed · 0 cancelled · 0 disputes</span>
                </div>
              </div>
            </div>

            <footer class="px-gutter-lg pb-gutter-lg">
              <button type="button" class="w-full inline-flex items-center justify-center px-gutter-md py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Select booth</span>
              </button>
            </footer>
          </article>

          <!-- Event Card 4: Fremont Vintage & Vinyl Flea -->
          <article data-component-id="card-event" data-component-type="card" data-component-variant="action" data-title="Fremont Vintage Vinyl Flea Fremont Canal Park Seattle WA" data-category="vintage" data-month="nov" data-price="95" data-trusted="true" class="event-card bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg overflow-hidden shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col justify-between h-full">
            <div>
              <div class="relative h-48 bg-light-surface-container">
                <img src="/images/event-4.webp" alt="Fremont Vintage and Vinyl Flea outdoor racks" class="w-full h-48 object-cover">
              </div>

              <div class="p-gutter-lg flex flex-col gap-gutter-md">
                <div class="flex items-start justify-between gap-gutter-sm">
                  <div class="flex flex-col gap-1">
                    <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary text-balance">Fremont Vintage &amp; Vinyl</h2>
                    <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Nov 7, 2026 · Canal Park, Seattle</p>
                  </div>
                  <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary tabular-nums shrink-0">95.00 USDC</span>
                </div>

                <!-- Booth availability + progress bar -->
                <div class="flex flex-col gap-1.5">
                  <div class="flex items-center justify-between gap-gutter-sm">
                    <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary tabular-nums">2 of 16 booths left</span>
                    <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant tabular-nums">88% booked</span>
                  </div>
                  <div class="w-full h-2 rounded-full bg-light-surface-container-high overflow-hidden" role="progressbar" aria-valuenow="88" aria-valuemin="0" aria-valuemax="100" aria-label="Booth availability">
                    <div class="h-full rounded-full bg-accent w-[88%]"></div>
                  </div>
                </div>

                <!-- Organiser Trust Badge + Bond -->
                <div class="pt-gutter-sm border-t border-light-outline-variant/40 flex flex-col gap-1.5">
                  <div class="flex flex-wrap items-center justify-between gap-gutter-xs">
                    <span class="inline-flex items-center gap-1 text-status-held-text font-label text-label-md">
                      <span class="material-symbols-outlined text-title-md" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">shield</span>
                      <span data-design-text-token="label-md">Trusted</span>
                    </span>
                    <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary tabular-nums">Bond: 200.00 USDC</span>
                  </div>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant tabular-nums">8 completed · 1 cancelled · 0 disputes</span>
                </div>
              </div>
            </div>

            <footer class="px-gutter-lg pb-gutter-lg">
              <button type="button" class="w-full inline-flex items-center justify-center px-gutter-md py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Select booth</span>
              </button>
            </footer>
          </article>

          <!-- Event Card 5: Silverlake Holiday Gift Bazaar -->
          <article data-component-id="card-event" data-component-type="card" data-component-variant="action" data-title="Silverlake Holiday Gift Bazaar Sunset Junction Los Angeles CA" data-category="makers" data-month="nov" data-price="310" data-trusted="true" class="event-card bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg overflow-hidden shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col justify-between h-full">
            <div>
              <div class="relative h-48 bg-light-surface-container">
                <img src="/images/event-5.webp" alt="Silverlake Holiday Gift Bazaar courtyard market" class="w-full h-48 object-cover">
              </div>

              <div class="p-gutter-lg flex flex-col gap-gutter-md">
                <div class="flex items-start justify-between gap-gutter-sm">
                  <div class="flex flex-col gap-1">
                    <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary text-balance">Silverlake Holiday Bazaar</h2>
                    <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Nov 14, 2026 · Sunset Junction, LA</p>
                  </div>
                  <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary tabular-nums shrink-0">310.00 USDC</span>
                </div>

                <!-- Booth availability + progress bar -->
                <div class="flex flex-col gap-1.5">
                  <div class="flex items-center justify-between gap-gutter-sm">
                    <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary tabular-nums">6 of 20 booths left</span>
                    <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant tabular-nums">70% booked</span>
                  </div>
                  <div class="w-full h-2 rounded-full bg-light-surface-container-high overflow-hidden" role="progressbar" aria-valuenow="70" aria-valuemin="0" aria-valuemax="100" aria-label="Booth availability">
                    <div class="h-full rounded-full bg-accent w-[70%]"></div>
                  </div>
                </div>

                <!-- Organiser Trust Badge + Bond -->
                <div class="pt-gutter-sm border-t border-light-outline-variant/40 flex flex-col gap-1.5">
                  <div class="flex flex-wrap items-center justify-between gap-gutter-xs">
                    <span class="inline-flex items-center gap-1 text-status-released-text font-label text-label-md">
                      <span class="material-symbols-outlined text-title-md" style="font-variation-settings: &#39;FILL&#39; 1;" aria-hidden="true">verified_user</span>
                      <span data-design-text-token="label-md">Verified</span>
                    </span>
                    <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary tabular-nums">Bond: 800.00 USDC</span>
                  </div>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant tabular-nums">31 completed · 0 cancelled · 0 disputes</span>
                </div>
              </div>
            </div>

            <footer class="px-gutter-lg pb-gutter-lg">
              <button type="button" class="w-full inline-flex items-center justify-center px-gutter-md py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Select booth</span>
              </button>
            </footer>
          </article>

          <!-- Event Card 6: Oakwood Neighbourhood Bake & Jam (New Organiser Tier) -->
          <article data-component-id="card-event" data-component-type="card" data-component-variant="action" data-title="Oakwood Neighbourhood Bake Jam Oakwood Pavilion Eugene OR" data-category="food" data-month="nov" data-price="75" data-trusted="false" class="event-card bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg overflow-hidden shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col justify-between h-full">
            <div>
              <div class="relative h-48 bg-light-surface-container">
                <img src="/images/event-6.webp" alt="Oakwood Neighbourhood Bake and Jam pavilion stalls" class="w-full h-48 object-cover">
              </div>

              <div class="p-gutter-lg flex flex-col gap-gutter-md">
                <div class="flex items-start justify-between gap-gutter-sm">
                  <div class="flex flex-col gap-1">
                    <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary text-balance">Oakwood Bake &amp; Jam</h2>
                    <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Nov 21, 2026 · Oakwood Pavilion, Eugene</p>
                  </div>
                  <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary tabular-nums shrink-0">75.00 USDC</span>
                </div>

                <!-- Booth availability + progress bar -->
                <div class="flex flex-col gap-1.5">
                  <div class="flex items-center justify-between gap-gutter-sm">
                    <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary tabular-nums">4 of 6 booths left</span>
                    <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant tabular-nums">33% booked</span>
                  </div>
                  <div class="w-full h-2 rounded-full bg-light-surface-container-high overflow-hidden" role="progressbar" aria-valuenow="33" aria-valuemin="0" aria-valuemax="100" aria-label="Booth availability">
                    <div class="h-full rounded-full bg-accent w-[33%]"></div>
                  </div>
                </div>

                <!-- Organiser Trust Badge + Bond -->
                <div class="pt-gutter-sm border-t border-light-outline-variant/40 flex flex-col gap-1.5">
                  <div class="flex flex-wrap items-center justify-between gap-gutter-xs">
                    <span class="inline-flex items-center gap-1 text-light-on-surface-variant font-label text-label-md">
                      <span class="material-symbols-outlined text-title-md" aria-hidden="true">shield</span>
                      <span data-design-text-token="label-md">New</span>
                    </span>
                    <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary tabular-nums">Bond: 150.00 USDC</span>
                  </div>
                  <span data-design-text-token="label-sm" class="font-label text-label-sm text-light-on-surface-variant tabular-nums">1 completed · 0 cancelled · 0 disputes</span>
                </div>
              </div>
            </div>

            <footer class="px-gutter-lg pb-gutter-lg">
              <button type="button" class="w-full inline-flex items-center justify-center px-gutter-md py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Select booth</span>
              </button>
            </footer>
          </article>

        </div>

        <!-- Empty Filter State -->
        <div id="empty-state" hidden class="bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg p-gutter-xl text-center flex flex-col items-center gap-gutter-md">
          <span class="material-symbols-outlined text-headline-lg text-light-on-surface-variant" aria-hidden="true">event_busy</span>
          <div class="flex flex-col gap-1">
            <h2 data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">No matching events found</h2>
            <p data-design-text-token="body-md" class="font-body text-body-md text-light-on-surface-variant">Try clearing a filter or searching for another city or market type.</p>
          </div>
          <button type="button" onclick="resetFilters()" class="px-gutter-md py-2 rounded bg-light-surface-container-low border border-light-outline-variant font-label text-label-lg text-light-primary hover:bg-light-surface-container cursor-pointer">
            <span data-design-text-token="label-lg">Reset filters</span>
          </button>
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
</template>
