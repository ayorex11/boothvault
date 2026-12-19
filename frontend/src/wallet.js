import { reactive } from 'vue'
import { StellarWalletsKit } from '@creit.tech/stellar-wallets-kit/sdk'
import { defaultModules } from '@creit.tech/stellar-wallets-kit/modules/utils'
import { Networks } from '@creit.tech/stellar-wallets-kit/types'
import { api, setToken } from './api'

const SESSION_KEY = 'bv-session'
const ROLE_KEY = 'bv-role'

export const wallet = reactive({
  address: '',
  token: '',
  connecting: false,
  error: '',
  role: localStorage.getItem(ROLE_KEY) || 'vendor',
})

export const shortAddress = (a) => (a ? `${a.slice(0, 4)}...${a.slice(-3)}` : '')

let kitReady = false
export function initKit() {
  if (kitReady) return
  StellarWalletsKit.init({ modules: defaultModules(), network: Networks.TESTNET })
  kitReady = true
}

export function setRole(role) {
  wallet.role = role
  localStorage.setItem(ROLE_KEY, role)
}

function friendly(e) {
  const msg = (e && (e.message || e.error)) || String(e)
  if (/signMessage/i.test(msg)) {
    return 'This wallet cannot sign login messages. Please use Varial (formerly Freighter) or xBull.'
  }
  return msg
}

/** Pick a wallet, prove ownership by signing a challenge, then store the session. */
export async function connect() {
  wallet.error = ''
  wallet.connecting = true
  try {
    initKit()
    const { address } = await StellarWalletsKit.authModal()
    const { message } = await api('/auth/challenge', { method: 'POST', body: { address } })
    const { signedMessage } = await StellarWalletsKit.signMessage(message, {
      address,
      networkPassphrase: Networks.TESTNET,
    })
    const res = await api('/auth/verify', { method: 'POST', body: { address, signature: signedMessage } })
    wallet.address = res.address
    wallet.token = res.token
    setToken(res.token)
    localStorage.setItem(SESSION_KEY, JSON.stringify({ address: res.address, token: res.token }))
  } catch (e) {
    wallet.error = friendly(e)
  } finally {
    wallet.connecting = false
  }
}

export async function disconnect() {
  try { initKit(); await StellarWalletsKit.disconnect() } catch { /* wallet may already be gone */ }
  wallet.address = ''
  wallet.token = ''
  setToken('')
  localStorage.removeItem(SESSION_KEY)
}

/** Call once at startup: reuse a saved session if the backend still accepts it. */
export async function restoreSession() {
  try {
    const s = JSON.parse(localStorage.getItem(SESSION_KEY) || 'null')
    if (!s?.token || !s?.address) return
    setToken(s.token)
    await api('/me')
    wallet.address = s.address
    wallet.token = s.token
  } catch {
    setToken('')
    localStorage.removeItem(SESSION_KEY)
  }
}
