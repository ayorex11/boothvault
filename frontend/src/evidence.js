import { upload } from './api'

export const MAX_FILES = 5
export const MAX_MB = 25
export const ACCEPT = 'image/jpeg,image/png,image/webp,image/gif,video/mp4,video/webm,video/quicktime,application/pdf'
const OK = ACCEPT.split(',')

/** Returns an error message, or '' if the chosen files are acceptable. */
export function checkFiles(files) {
  if (files.length > MAX_FILES) return `Please attach at most ${MAX_FILES} files at a time.`
  for (const f of files) {
    if (!OK.includes(f.type)) return `${f.name} is not a supported type. Use photos, MP4/WebM video, or PDF.`
    if (f.size > MAX_MB * 1024 * 1024) return `${f.name} is larger than ${MAX_MB} MB.`
  }
  return ''
}

/** Upload files one by one. Returns a list of failure messages (empty means all uploaded). */
export async function uploadAll(bookingId, files) {
  const failed = []
  for (const f of files) {
    try { await upload(`/disputes/${bookingId}/evidence`, f) } catch (e) { failed.push(`${f.name}: ${e.message}`) }
  }
  return failed
}

export const fileUrl = (id) => `/api/evidence/${id}/file`
export const prettySize = (n) => (n >= 1048576 ? (n / 1048576).toFixed(1) + ' MB' : Math.max(1, Math.round(n / 1024)) + ' KB')
