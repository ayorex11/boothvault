import { api } from './api'
import * as chain from './chain'
import { EXPLORER } from './config'

const IMAGE_COUNT = 6
export const CATEGORIES = ['Makers & Craft', 'Vintage & Vinyl', 'Food & Drink', 'Ceramics & Art', 'Holiday Market']
export const defaultImage = (id = 1) => `/images/event-${((id - 1) % IMAGE_COUNT) + 1}.webp`

/** Organiser track record -> badge. Thresholds are deliberately simple. */
export function tierOf(s) {
  if (s.cancelled > 0 || s.lostDisputes > 0) {
    return { label: 'Mixed record', icon: 'warning', cls: 'text-status-disputed-text' }
  }
  if (s.completed >= 3) return { label: 'Verified', icon: 'verified_user', cls: 'text-status-released-text' }
  if (s.completed >= 1) return { label: 'Trusted', icon: 'shield', cls: 'text-status-held-text' }
  return { label: 'New organiser', icon: 'person', cls: 'text-status-refunded-text' }
}

export function windowLabel(sec) {
  if (sec < 3600) { const m = Math.round(sec / 60); return `${m} minute${m === 1 ? '' : 's'}` }
  const h = Math.round(sec / 3600)
  return `${h} hour${h === 1 ? '' : 's'}`
}

const dateLong = (t) => new Date(t * 1000).toLocaleDateString('en-US', { weekday: 'long', month: 'short', day: 'numeric', year: 'numeric' })
const dateShort = (t) => new Date(t * 1000).toLocaleDateString('en-US', { month: 'short', day: 'numeric', year: 'numeric' })
const timeStr = (t) => new Date(t * 1000).toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' })

function build(meta, c, stats) {
  const left = c.capacity - c.booked
  const now = Date.now() / 1000
  const closed = c.cancelled || now >= c.eventTime
  const tier = tierOf(stats)
  return {
    id: meta.on_chain_id,
    title: meta.title,
    description: meta.description,
    location: meta.location,
    category: meta.category,
    organiser: c.organiser,
    initials: (meta.title || 'E').slice(0, 2).toUpperCase(),
    price: c.price,
    bond: c.bond,
    capacity: c.capacity,
    booked: c.booked,
    left,
    pct: Math.round((c.booked / c.capacity) * 100),
    soldOut: left <= 0,
    cancelled: c.cancelled,
    completed: c.completed,
    completedAt: c.completedAt,
    openDisputes: c.openDisputes,
    bondClaimed: c.bondClaimed,
    eventTime: c.eventTime,
    closed,
    dateLong: dateLong(c.eventTime),
    dateShort: dateShort(c.eventTime),
    timeStr: timeStr(c.eventTime),
    windowSecs: c.disputeWindow,
    windowLabel: windowLabel(c.disputeWindow),
    image: meta.image_url || defaultImage(meta.on_chain_id),
    stats,
    tier,
    statusLabel: c.cancelled ? 'Cancelled' : c.completed ? 'Completed' : closed ? 'Event started' : left <= 0 ? 'Sold out' : 'Escrow active',
  }
}

const statsCache = new Map()
const statsFor = (addr) => {
  if (!statsCache.has(addr)) statsCache.set(addr, chain.getStats(addr))
  return statsCache.get(addr)
}

async function combine(meta) {
  const c = await chain.getEvent(meta.on_chain_id)
  // Ignore metadata posted by someone who is not the on-chain organiser.
  if (c.organiser !== meta.organiser) return null
  return build(meta, c, await statsFor(c.organiser))
}

export async function loadEvents() {
  statsCache.clear()
  const metas = await api('/events')
  const all = await Promise.all(metas.map((m) => combine(m).catch(() => null)))
  return all.filter(Boolean)
}

export async function loadEvent(id) {
  statsCache.clear()
  const meta = await api(`/events/${id}`).catch(() => null)
  if (!meta) return null
  const ev = await combine(meta)
  if (!ev) return null
  const txs = await api(`/events/${id}/tx`).catch(() => [])
  const created = txs.find((t) => t.kind === 'create_event')
  ev.txHash = created ? created.tx_hash : ''
  ev.txShort = created ? `${created.tx_hash.slice(0, 4)}...${created.tx_hash.slice(-4)}` : 'contract'
  ev.txUrl = created ? `${EXPLORER}/tx/${created.tx_hash}` : `${EXPLORER}/contract/`
  return ev
}

export const recordTx = (hash, kind, eventId, bookingId) =>
  api('/tx', { method: 'POST', body: { tx_hash: hash, kind, event_id: eventId ?? null, booking_id: bookingId ?? null } }).catch(() => {})

/** An event that exists on-chain but has no saved details (e.g. made from the command line). */
async function looseEvent(id) {
  const c = await chain.getEvent(id)
  const meta = { on_chain_id: id, title: `Event #${id}`, description: '', location: '', category: '', image_url: '', organiser: c.organiser }
  return build(meta, c, await statsFor(c.organiser))
}

/** Every booking on the contract, each joined with its event. Fine at demo scale. */
export async function loadBookings(preloaded) {
  const [n, events] = await Promise.all([chain.bookingCount(), preloaded || loadEvents()])
  const byId = new Map(events.map((e) => [e.id, e]))
  const raw = await Promise.all(Array.from({ length: n }, (_, i) => chain.getBooking(i + 1)))
  for (const eid of new Set(raw.map((b) => b.eventId))) {
    if (!byId.has(eid)) byId.set(eid, await looseEvent(eid))
  }
  return raw.map((b) => ({ ...b, event: byId.get(b.eventId) }))
}

/** One booking with its event attached. */
export async function loadBookingView(id) {
  const b = await chain.getBooking(id)
  const event = (await loadEvent(b.eventId)) || (await looseEvent(b.eventId))
  return { ...b, event }
}
