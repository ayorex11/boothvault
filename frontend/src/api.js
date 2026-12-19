// Thin wrapper around the Axum backend. In dev, Vite proxies /api to localhost:3000.
let token = ''
export const setToken = (t) => { token = t }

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
