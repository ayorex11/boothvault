<!-- Ported from Stitch: boothvault_create_event -->
<template>
<div class="min-h-screen flex flex-col">

    <!-- Top Navigation Bar (Shared App Shell) -->
    <AppHeader />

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
            <button id="step-tab-1" type="button" @click="step = 1" :class="step === 1 ? 'w-full flex items-center gap-2.5 p-2 rounded-md bg-accent-soft/60 text-left cursor-pointer transition-colors duration-state-change' : 'w-full flex items-center gap-2.5 p-2 rounded-md hover:bg-light-surface-container-low text-left cursor-pointer transition-colors duration-state-change'">
              <span id="step-badge-1" :class="step === 1 ? 'w-7 h-7 rounded-full bg-accent text-on-accent flex items-center justify-center shrink-0 font-label text-label-md tabular-nums' : 'w-7 h-7 rounded-full bg-light-surface-container text-light-on-surface-variant flex items-center justify-center shrink-0 font-label text-label-md tabular-nums'">1</span>
              <span class="flex flex-col min-w-0">
                <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary">Details</span>
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant truncate">Title &amp; photo</span>
              </span>
            </button>
          </li>
          <li>
            <button id="step-tab-2" type="button" @click="step = 2" :class="step === 2 ? 'w-full flex items-center gap-2.5 p-2 rounded-md bg-accent-soft/60 text-left cursor-pointer transition-colors duration-state-change' : 'w-full flex items-center gap-2.5 p-2 rounded-md hover:bg-light-surface-container-low text-left cursor-pointer transition-colors duration-state-change'">
              <span id="step-badge-2" :class="step === 2 ? 'w-7 h-7 rounded-full bg-accent text-on-accent flex items-center justify-center shrink-0 font-label text-label-md tabular-nums' : 'w-7 h-7 rounded-full bg-light-surface-container text-light-on-surface-variant flex items-center justify-center shrink-0 font-label text-label-md tabular-nums'">2</span>
              <span class="flex flex-col min-w-0">
                <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Booths</span>
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant truncate">Price &amp; date</span>
              </span>
            </button>
          </li>
          <li>
            <button id="step-tab-3" type="button" @click="step = 3" :class="step === 3 ? 'w-full flex items-center gap-2.5 p-2 rounded-md bg-accent-soft/60 text-left cursor-pointer transition-colors duration-state-change' : 'w-full flex items-center gap-2.5 p-2 rounded-md hover:bg-light-surface-container-low text-left cursor-pointer transition-colors duration-state-change'">
              <span id="step-badge-3" :class="step === 3 ? 'w-7 h-7 rounded-full bg-accent text-on-accent flex items-center justify-center shrink-0 font-label text-label-md tabular-nums' : 'w-7 h-7 rounded-full bg-light-surface-container text-light-on-surface-variant flex items-center justify-center shrink-0 font-label text-label-md tabular-nums'">3</span>
              <span class="flex flex-col min-w-0">
                <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant">Protection</span>
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant truncate">Bond &amp; window</span>
              </span>
            </button>
          </li>
          <li>
            <button id="step-tab-4" type="button" @click="step = 4" :class="step === 4 ? 'w-full flex items-center gap-2.5 p-2 rounded-md bg-accent-soft/60 text-left cursor-pointer transition-colors duration-state-change' : 'w-full flex items-center gap-2.5 p-2 rounded-md hover:bg-light-surface-container-low text-left cursor-pointer transition-colors duration-state-change'">
              <span id="step-badge-4" :class="step === 4 ? 'w-7 h-7 rounded-full bg-accent text-on-accent flex items-center justify-center shrink-0 font-label text-label-md tabular-nums' : 'w-7 h-7 rounded-full bg-light-surface-container text-light-on-surface-variant flex items-center justify-center shrink-0 font-label text-label-md tabular-nums'">4</span>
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
          <section v-show="step === 1" id="step-panel-1" aria-labelledby="step-1-heading" class="flex flex-col gap-gutter-lg">
            <div class="flex flex-col gap-1">
              <h2 id="step-1-heading" data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary">Step 1: Event details</h2>
              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Help local vendors understand what your market is about and where it takes place.</p>
            </div>

            <div class="flex flex-col gap-gutter-md">
              <div class="flex flex-col gap-1.5">
                <label for="input-title" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Event title</label>
                <input id="input-title" v-model="f.title" type="text" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md text-light-on-surface focus:border-light-primary focus:ring-1 focus:ring-light-primary">
              </div>

              <div class="flex flex-col gap-1.5">
                <label for="input-description" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Description</label>
                <textarea id="input-description" v-model="f.description" rows="3" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md text-light-on-surface focus:border-light-primary focus:ring-1 focus:ring-light-primary"></textarea>
              </div>

              <div class="grid grid-cols-1 sm:grid-cols-2 gap-gutter-md">
                <div class="flex flex-col gap-1.5">
                  <label for="input-location" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Location</label>
                  <input id="input-location" v-model="f.location" type="text" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md text-light-on-surface focus:border-light-primary focus:ring-1 focus:ring-light-primary">
                </div>

                <div class="flex flex-col gap-1.5">
                  <label for="input-category" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Category</label>
                  <select id="input-category" v-model="f.category" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md text-light-on-surface focus:border-light-primary focus:ring-1 focus:ring-light-primary">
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
                    <img :src="f.image_url || defaultImg" alt="Cover preview" @error="f.image_url = ''" class="w-16 h-16 rounded object-cover border border-light-outline-variant/60 shrink-0">
                    <div class="flex flex-col gap-0.5">
                      <span data-design-text-token="label-md" class="font-label text-label-md text-light-primary">Cover photo</span>
                      <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Optional. Paste a link to an image, or leave blank for a default.</span>
                    </div>
                  </div>
                  <input type="url" v-model="f.image_url" placeholder="https://... image link" class="w-full sm:w-64 rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2 font-body text-body-sm text-light-on-surface focus:border-light-primary focus:ring-1 focus:ring-light-primary">
                </div>
              </div>
            </div>

            <div class="pt-gutter-md border-t border-light-outline-variant/40 flex items-center justify-end">
              <button type="button" @click="step = 2" class="inline-flex items-center gap-gutter-sm px-gutter-xl py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Continue to booths</span>
                <span class="material-symbols-outlined text-title-md" aria-hidden="true">arrow_forward</span>
              </button>
            </div>
          </section>

          <!-- STEP 2: Booths & Schedule -->
          <section v-show="step === 2" id="step-panel-2" aria-labelledby="step-2-heading" class="flex flex-col gap-gutter-lg">
            <div class="flex flex-col gap-1">
              <h2 id="step-2-heading" data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary">Step 2: Booths &amp; schedule</h2>
              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Set your booth price in USDC, total booth capacity, and market date.</p>
            </div>

            <div class="grid grid-cols-1 sm:grid-cols-2 gap-gutter-md">
              <div class="flex flex-col gap-1.5">
                <label for="input-price" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Booth price (USDC)</label>
                <div class="relative">
                  <input id="input-price" v-model="f.price" type="number" step="0.01" min="1" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant pl-gutter-md pr-16 py-2.5 font-body text-body-md text-light-on-surface tabular-nums focus:border-light-primary focus:ring-1 focus:ring-light-primary">
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant absolute right-3 top-1/2 -translate-y-1/2">USDC</span>
                </div>
              </div>

              <div class="flex flex-col gap-1.5">
                <label for="input-booths" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Number of booths</label>
                <input id="input-booths" v-model="f.booths" type="number" min="1" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md text-light-on-surface tabular-nums focus:border-light-primary focus:ring-1 focus:ring-light-primary">
              </div>

              <div class="flex flex-col gap-1.5">
                <label for="input-date" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Event date</label>
                <input id="input-date" v-model="f.date" type="date" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md text-light-on-surface focus:border-light-primary focus:ring-1 focus:ring-light-primary">
              </div>

              <div class="flex flex-col gap-1.5">
                <label for="input-time" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Start time</label>
                <input id="input-time" v-model="f.time" type="time" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md text-light-on-surface focus:border-light-primary focus:ring-1 focus:ring-light-primary">
              </div>
            </div>

            <p v-if="hostBusy" role="alert" class="rounded-md bg-status-disputed-bg/60 border border-status-disputed-text/25 px-gutter-md py-2 font-body text-body-sm text-status-disputed-text">You already host an event on this date. Organisers can host one event per date, so pick a different day, or cancel your other event first.</p>
          <div class="rounded-md bg-light-surface-container-low p-gutter-md flex items-center justify-between gap-gutter-sm">
              <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Maximum escrow if all booths sell</span>
              <span id="calc-max-escrow" data-design-text-token="title-md" class="font-headline text-title-md text-light-primary tabular-nums">{{ maxEscrow }}</span>
            </div>

            <div class="pt-gutter-md border-t border-light-outline-variant/40 flex items-center justify-between gap-gutter-sm">
              <button type="button" @click="step = 1" class="px-gutter-lg py-2.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Back</span>
              </button>
              <button type="button" @click="step = 3" class="inline-flex items-center gap-gutter-sm px-gutter-xl py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Continue to protection</span>
                <span class="material-symbols-outlined text-title-md" aria-hidden="true">arrow_forward</span>
              </button>
            </div>
          </section>

          <!-- STEP 3: Vendor Protection & Bond -->
          <section v-show="step === 3" id="step-panel-3" aria-labelledby="step-3-heading" class="flex flex-col gap-gutter-lg">
            <div class="flex flex-col gap-1">
              <h2 id="step-3-heading" data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary">Step 3: Protection &amp; bond</h2>
              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Choose how long vendors have to raise a dispute after the event, and set your staked bond.</p>
            </div>

            <div class="flex flex-col gap-gutter-md">
              <div class="flex flex-col gap-1.5">
                <label for="input-window" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Post-event dispute window</label>
                <select id="input-window" v-model="f.window" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md text-light-on-surface focus:border-light-primary focus:ring-1 focus:ring-light-primary"><option value="120">2 minutes (demo)</option><option value="3600">1 hour after event ends</option><option value="86400">24 hours after event ends</option><option value="172800">48 hours after event ends (Recommended)</option><option value="259200">72 hours after event ends</option></select>
              </div>

              <div class="flex flex-col gap-1.5">
                <label for="input-policy" class="font-label text-label-lg text-light-primary">Vendor cancellation policy</label>
                <select id="input-policy" v-model="f.policy" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant px-gutter-md py-2.5 font-body text-body-md text-light-on-surface focus:border-light-primary focus:ring-1 focus:ring-light-primary"><option v-for="p in POLICIES" :key="p.id" :value="p.id">{{ p.label }}</option></select>
                <span class="font-body text-body-sm text-light-on-surface-variant">When a vendor cancels, they get the refund shown above and the rest goes to you. Their booth reopens for someone else.</span>
              </div>

              <div class="flex flex-col gap-1.5">
                <label for="input-bond" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Organiser bond amount (USDC)</label>
                <div class="relative">
                  <input id="input-bond" v-model="f.bond" type="number" step="10" min="0" class="w-full rounded-md bg-light-surface-container-lowest border border-light-outline-variant pl-gutter-md pr-16 py-2.5 font-body text-body-md text-light-on-surface tabular-nums focus:border-light-primary focus:ring-1 focus:ring-light-primary">
                  <span data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant absolute right-3 top-1/2 -translate-y-1/2">USDC</span>
                </div>
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">A bigger bond builds more trust. It is returned after a clean event.</span>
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
              <button type="button" @click="step = 2" class="px-gutter-lg py-2.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Back</span>
              </button>
              <button type="button" @click="step = 4" class="inline-flex items-center gap-gutter-sm px-gutter-xl py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Continue to review</span>
                <span class="material-symbols-outlined text-title-md" aria-hidden="true">arrow_forward</span>
              </button>
            </div>
          </section>

          <!-- STEP 4: Review & Sign -->
          <section v-show="step === 4" id="step-panel-4" aria-labelledby="step-4-heading" class="flex flex-col gap-gutter-lg">
            <div class="flex flex-col gap-1">
              <h2 id="step-4-heading" data-design-text-token="headline-md" class="font-headline text-headline-md text-light-primary">Step 4: Review &amp; sign</h2>
              <p data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Confirm your event terms and stake your bond into the BoothVault escrow contract.</p>
            </div>

            <div class="rounded-md bg-light-surface-container-low p-gutter-md flex flex-col gap-gutter-sm">
              <div class="flex items-center justify-between gap-gutter-sm">
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Event</span>
                <span id="review-title" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">{{ f.title || '—' }}</span>
              </div>
              <div class="flex items-center justify-between gap-gutter-sm">
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Schedule</span>
                <span id="review-date" data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface">{{ whenLabel }}</span>
              </div>
              <div class="flex items-center justify-between gap-gutter-sm">
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Booths &amp; price</span>
                <span id="review-booths" data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface tabular-nums">{{ f.booths + ' booths · ' + usd(f.price) + ' each' }}</span>
              </div>
              <div class="flex items-center justify-between gap-gutter-sm">
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Dispute window</span>
                <span id="review-window" data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface">{{ windowText }}</span>
              </div>
              <div class="pt-gutter-sm border-t border-light-outline-variant/50 flex items-center justify-between gap-gutter-sm">
                <span data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary">Bond to stake now</span>
                <span id="review-bond" data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">{{ usd(f.bond) }}</span>
              </div>
            </div>

            <div class="pt-gutter-md border-t border-light-outline-variant/40 flex items-center justify-between gap-gutter-sm">
              <button type="button" @click="step = 3" class="px-gutter-lg py-2.5 rounded bg-light-surface-container-lowest text-light-primary border border-light-outline-variant font-label text-label-lg hover:bg-light-surface-container-low transition-colors duration-state-change cursor-pointer">
                <span data-design-text-token="label-lg">Back</span>
              </button>
              <button id="publish-btn" type="button" @click="publish" :disabled="busy" class="inline-flex items-center gap-gutter-sm px-gutter-xl py-2.5 rounded bg-accent text-on-accent font-label text-label-lg hover:bg-light-secondary transition-colors duration-state-change cursor-pointer">
                <span class="material-symbols-outlined text-title-md" aria-hidden="true">{{ busy ? 'Waiting for wallet...' : 'Stake bond and publish' }}</span>
                <span data-design-text-token="label-lg">Stake bond and publish</span>
              </button>
            </div>
          </section>

        </div>

        <!-- Right Column: Live Summary Card -->
        <aside aria-labelledby="live-summary-heading" class="lg:col-span-5 bg-light-surface-container-lowest border border-light-outline-variant/60 rounded-lg overflow-hidden shadow-[0_8px_24px_-4px_rgba(0,17,42,0.06)] flex flex-col">
          <div class="relative h-44 bg-light-surface-container">
            <img :src="f.image_url || defaultImg" :alt="f.title" @error="f.image_url = ''" class="w-full h-full object-cover">
            <span id="preview-category" data-design-text-token="label-md" class="font-label text-label-md px-3 py-1 rounded-full bg-light-surface-container-lowest text-light-primary shadow-sm absolute top-gutter-md left-gutter-md">{{ f.category }}</span>
          </div>

          <div class="p-gutter-lg flex flex-col gap-gutter-md">
            <div class="flex flex-col gap-1">
              <h2 id="live-summary-heading" data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary">{{ f.title || 'Your event title' }}</h2>
              <p id="preview-meta" data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">{{ dateShort + ' · ' + (f.location || 'Location') }}</p>
            </div>

            <div class="rounded-md bg-light-surface-container-low p-gutter-md flex items-center justify-between gap-gutter-sm">
              <div class="flex flex-col gap-0.5">
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Booth fee</span>
                <span id="preview-price" data-design-text-token="title-lg" class="font-headline text-title-lg text-light-primary tabular-nums">{{ usd(f.price) }}</span>
              </div>
              <div class="flex flex-col items-end gap-0.5">
                <span data-design-text-token="body-sm" class="font-body text-body-sm text-light-on-surface-variant">Capacity</span>
                <span id="preview-booths" data-design-text-token="label-lg" class="font-label text-label-lg text-light-primary tabular-nums">{{ f.booths + ' booths' }}</span>
              </div>
            </div>

            <div class="pt-gutter-sm border-t border-light-outline-variant/40 flex items-center justify-between gap-gutter-sm flex-wrap">
              <span class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-light-surface-container-low" :class="myTier.cls"><span class="material-symbols-outlined text-body-md" aria-hidden="true">{{ myTier.icon }}</span><span class="font-label text-label-md">{{ myTier.label }}</span></span>
              <span id="preview-bond" data-design-text-token="label-md" class="font-label text-label-md text-light-on-surface-variant tabular-nums">{{ 'Bond: ' + usd(f.bond) }}</span>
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

<script setup>
import { reactive, ref, computed, watch, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import AppHeader from '../components/AppHeader.vue'
import { wallet, connect } from '../wallet'
import * as chain from '../chain'
import { api } from '../api'
import { toUnits, money, explainError } from '../chainutil'
import { notify } from '../ui'
import { EXPLORER } from '../config'
import { CATEGORIES, POLICIES, defaultImage, windowLabel, recordTx, tierOf } from '../events'

const router = useRouter()
const step = ref(1)
const busy = ref(false)
const defaultImg = defaultImage(1)

const soon = new Date(Date.now() + 10 * 60 * 1000)
const f = reactive({
  title: '', description: '', location: '', category: CATEGORIES[0], image_url: '',
  price: '10', booths: '5',
  date: soon.toLocaleDateString('sv-SE'),
  time: soon.toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' }),
  window: '120', bond: '20', policy: 'flexible',
})

// What a vendor would see next to your name, based on your real on-chain record.
const myTier = ref(tierOf({ completed: 0, cancelled: 0, lostDisputes: 0 }))
async function loadTier() {
  if (!wallet.address) return
  try { myTier.value = tierOf(await chain.getStats(wallet.address)) } catch { /* keep the default badge */ }
}
onMounted(loadTier)
watch(() => wallet.address, loadTier)
// Booth price x number of booths: the most that can ever sit in escrow for this event.
const maxEscrow = computed(() => {
  try { return money(toUnits(f.price || '0') * BigInt(Math.max(0, Math.floor(Number(f.booths) || 0)))) } catch { return '—' }
})
const policy = computed(() => POLICIES.find((p) => p.id === f.policy) || POLICIES[0])
const eventTime = computed(() => Math.floor(new Date(`${f.date}T${f.time}`).getTime() / 1000))
// An organiser can host one event per date. Warn on the date field instead of after four steps.
const hostBusy = ref(false)
async function checkHost() {
  if (!wallet.address || !f.date || !f.time || Number.isNaN(eventTime.value)) { hostBusy.value = false; return }
  hostBusy.value = await chain.hostingThatDay(wallet.address, eventTime.value).catch(() => false)
}
watch(() => [wallet.address, f.date, f.time], checkHost)
onMounted(checkHost)
const dateShort = computed(() => (f.date ? new Date(eventTime.value * 1000).toLocaleDateString('en-US', { month: 'short', day: 'numeric', year: 'numeric' }) : 'Date'))
const whenLabel = computed(() => (f.date ? new Date(eventTime.value * 1000).toLocaleString('en-US', { dateStyle: 'medium', timeStyle: 'short' }) : '—'))
const windowText = computed(() => windowLabel(Number(f.window)))
const usd = (v) => { try { return money(toUnits(v || '0')) } catch { return '—' } }

function validate() {
  if (hostBusy.value) return 'You already host an event on that date. Pick a different date, or cancel your other event first.'
  if (!f.title.trim()) return 'Give your event a title.'
  if (!/^\d+$/.test(String(f.booths)) || Number(f.booths) < 1) return 'Booths must be a whole number, at least 1.'
  try { if (toUnits(f.price) <= 0n) return 'Booth price must be more than zero.' } catch (e) { return e.message }
  try { toUnits(f.bond) } catch (e) { return 'Bond: ' + e.message }
  if (!f.date || !f.time || eventTime.value < Date.now() / 1000 + 120) return 'Pick an event time at least a couple of minutes from now.'
  return ''
}

async function publish() {
  const problem = validate()
  if (problem) { notify(problem, { type: 'error' }); return }
  if (!wallet.address) { await connect(); if (!wallet.address) return }
  busy.value = true
  try {
    notify('Approve the transaction in your wallet. This stakes your bond.', { sticky: true })
    const { hash, value: id } = await chain.createEvent(wallet.address, {
      price: f.price, capacity: Number(f.booths), eventTime: eventTime.value,
      disputeWindow: Number(f.window), bond: f.bond,
      fullBefore: policy.value.full, halfBefore: policy.value.half,
    })
    await api('/events', { method: 'POST', body: {
      on_chain_id: id, title: f.title.trim(), description: f.description, location: f.location,
      category: f.category, image_url: f.image_url, event_time: eventTime.value,
    } })
    await recordTx(hash, 'create_event', id)
    notify('Event published on Stellar.', { type: 'success', link: `${EXPLORER}/tx/${hash}` })
    router.push(`/events/${id}`)
  } catch (e) {
    console.error('[publish]', e)
    notify(explainError(e), { type: 'error' })
  } finally {
    busy.value = false
  }
}
</script>
