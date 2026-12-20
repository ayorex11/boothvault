import { api } from './api'
import { ADMIN_ADDRESS } from './config'

/**
 * Everything known about one dispute. The backend stores whatever anyone posts, so we keep only
 * what came from the real parties: the booking's owner, the event's organiser, and the admin.
 */
export async function loadDispute(booking) {
  const id = booking.id
  const [rows, notes, files] = await Promise.all([
    api(`/disputes/${id}`).catch(() => []),
    api(`/disputes/${id}/notes`).catch(() => []),
    api(`/disputes/${id}/evidence`).catch(() => []),
  ])
  const vendor = booking.owner
  const organiser = booking.event.organiser
  const trusted = new Set([vendor, organiser, ADMIN_ADDRESS])
  const statements = notes.filter((n) => n.kind === 'statement')
  const requests = notes.filter((n) => n.kind === 'evidence_request' && n.author === ADMIN_ADDRESS)
  return {
    dispute: rows.find((r) => r.raised_by === vendor) || null,
    vendorStatements: statements.filter((n) => n.author === vendor),
    organiserStatements: statements.filter((n) => n.author === organiser),
    adminNotes: notes.filter((n) => n.kind === 'admin_note' && n.author === ADMIN_ADDRESS),
    request: requests.length ? requests[requests.length - 1] : null,
    evidence: files.filter((f) => trusted.has(f.uploader)),
  }
}

export const postNote = (bookingId, kind, body, deadline = null) =>
  api(`/disputes/${bookingId}/notes`, { method: 'POST', body: { kind, body, deadline } })

export const when = (t) => new Date(t * 1000).toLocaleString('en-US', { dateStyle: 'medium', timeStyle: 'short' })
