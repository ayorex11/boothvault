import { createRouter, createWebHistory } from 'vue-router'

const routes = [
  { path: '/', name: 'Landing', component: () => import('./views/Landing.vue') },
  { path: '/events', name: 'BrowseEvents', component: () => import('./views/BrowseEvents.vue') },
  { path: '/events/:id', name: 'EventDetail', component: () => import('./views/EventDetail.vue') },
  { path: '/bookings', name: 'MyBookings', component: () => import('./views/MyBookings.vue') },
  { path: '/marketplace', name: 'Marketplace', component: () => import('./views/Marketplace.vue') },
  { path: '/bookings/:id/dispute', name: 'RaiseDispute', component: () => import('./views/RaiseDispute.vue') },
  { path: '/bookings/:id/dispute/status', name: 'DisputeStatus', component: () => import('./views/DisputeStatus.vue') },
  { path: '/organiser', name: 'OrganiserDashboard', component: () => import('./views/OrganiserDashboard.vue') },
  { path: '/organiser/new', name: 'CreateEvent', component: () => import('./views/CreateEvent.vue') },
  { path: '/admin', name: 'AdminDisputes', component: () => import('./views/AdminDisputes.vue') },
]

export default createRouter({
  history: createWebHistory(),
  routes,
  scrollBehavior: () => ({ top: 0 }),
})
