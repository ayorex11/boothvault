<template>
  <main class="mx-auto max-w-2xl p-8">
    <h1 class="font-headline text-headline-md mb-2">All screens</h1>
    <p class="mb-6 text-light-on-surface-variant">Developer index of every Stitch design, kept while we wire each one to live data.</p>
    <ul class="space-y-2">
    <li><router-link class="text-accent underline" to="/">Landing</router-link> <span class="text-light-on-surface-variant">/</span></li>
    <li><router-link class="text-accent underline" to="/events">BrowseEvents</router-link> <span class="text-light-on-surface-variant">/events</span></li>
    <li><router-link class="text-accent underline" to="/events/1">EventDetail</router-link> <span class="text-light-on-surface-variant">/events/1</span></li>
    <li><router-link class="text-accent underline" to="/preview/wallet-confirm">WalletConfirm</router-link> <span class="text-light-on-surface-variant">/preview/wallet-confirm</span></li>
    <li><router-link class="text-accent underline" to="/bookings">MyBookings</router-link> <span class="text-light-on-surface-variant">/bookings</span></li>
    <li><router-link class="text-accent underline" to="/marketplace">Marketplace</router-link> <span class="text-light-on-surface-variant">/marketplace</span></li>
    <li><router-link class="text-accent underline" to="/preview/list-for-resale">ListForResale</router-link> <span class="text-light-on-surface-variant">/preview/list-for-resale</span></li>
    <li><router-link class="text-accent underline" to="/bookings/1/dispute">RaiseDispute</router-link> <span class="text-light-on-surface-variant">/bookings/1/dispute</span></li>
    <li><router-link class="text-accent underline" to="/bookings/1/dispute/status">DisputeStatus</router-link> <span class="text-light-on-surface-variant">/bookings/1/dispute/status</span></li>
    <li><router-link class="text-accent underline" to="/organiser">OrganiserDashboard</router-link> <span class="text-light-on-surface-variant">/organiser</span></li>
    <li><router-link class="text-accent underline" to="/preview/cancel-event">CancelEvent</router-link> <span class="text-light-on-surface-variant">/preview/cancel-event</span></li>
    <li><router-link class="text-accent underline" to="/organiser/new">CreateEvent</router-link> <span class="text-light-on-surface-variant">/organiser/new</span></li>
    <li><router-link class="text-accent underline" to="/admin">AdminDisputes</router-link> <span class="text-light-on-surface-variant">/admin</span></li>
    </ul>
  </main>
</template>
