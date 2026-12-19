// Thin wrapper around the Axum backend. In dev, Vite proxies /api to localhost:3000.
let token = ''
export const setToken = (t) => { token = t }

/** Upload one file as the raw request body (used for dispute evidence). */
export async function upload(path, file) {
  const res = await fetch('/api' + path, {
    method: 'POST',
    headers: {
      'content-type': file.type || 'application/octet-stream',
      'x-filename': encodeURIComponent(file.name),
      ...(token ? { authorization: 'Bearer ' + token } : {}),
    },
    body: file,
  })
  const text = await res.text()
  if (!res.ok) throw new Error(text || res.statusText)
  return JSON.parse(text)
}

export async function api(path, { method = 'GET', body } = {}) {
  const res = await fetch('/api' + path, {
    method,
    headers: {
      'content-type': 'application/json',
      ...(token ? { authorization: 'Bearer ' + token } : {}),
    },
    body: body ? JSON.stringify(body) : undefined,
  })
  const text = await res.text()
  let data = text
  try { data = JSON.parse(text) } catch { /* plain text response */ }
  if (!res.ok) throw new Error((typeof data === 'string' && data) || res.statusText)
  return data
}
