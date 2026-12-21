// Pure helpers (no browser or wallet code) so they can be tested in Node.
import { Address, nativeToScVal } from '@stellar/stellar-sdk'

const ONE = 10_000_000n // USDC has 7 decimals on Stellar

/** "12.5" -> 125000000n. Throws on bad input. */
export function toUnits(x) {
  const s = String(x).trim()
  if (!/^\d+(\.\d{1,7})?$/.test(s)) throw new Error('Enter a valid amount (up to 7 decimals).')
  const [w, f = ''] = s.split('.')
  return BigInt(w) * ONE + BigInt(f.padEnd(7, '0'))
}

/** 125000000n -> "12.50 USDC" */
export function money(u) {
  const n = Number(BigInt(u)) / 1e7
  return n.toLocaleString('en-US', { minimumFractionDigits: 2, maximumFractionDigits: 2 }) + ' USDC'
}

/** Typed ScVal builders for contract arguments. */
export const A = {
  addr: (a) => new Address(a).toScVal(),
  u32: (n) => nativeToScVal(Number(n), { type: 'u32' }),
  u64: (n) => nativeToScVal(BigInt(n), { type: 'u64' }),
  i128: (n) => nativeToScVal(BigInt(n), { type: 'i128' }),
  bool: (b) => nativeToScVal(Boolean(b), { type: 'bool' }),
}

const CONTRACT_ERRORS = {
  1: 'That item was not found on-chain.',
  2: 'Some of the values are not valid.',
  3: 'This event is sold out.',
  4: 'This event has been cancelled.',
  5: 'It is too early for that action.',
  6: 'That has already been done.',
  7: 'This booking is not in the right state for that.',
  8: 'The time window for that action has closed.',
  9: 'This booking is not listed for sale.',
  10: 'The price changed. Please review it and try again.',
  11: 'There is nothing to claim.',
  12: 'Organisers cannot book or buy booths at their own events.',
  13: 'You already have a booth at this event. Each wallet can hold one booth per event.',
  14: 'It is too late to cancel for a refund. You can still list the booking for resale.',
  16: 'You already host an event on that date. Pick a different date, or cancel your other event first.',
  15: 'You already hold a booth at another event on the same date. Cancel that booking first, or pick a different date.',
}

/** Turn wallet, RPC and contract failures into one plain sentence. */
export function explainError(e) {
  const raw = (e && (e.message || e.error)) || String(e)
  const m = /Error\(Contract, #(\d+)\)/.exec(raw)
  if (m && CONTRACT_ERRORS[m[1]]) return CONTRACT_ERRORS[m[1]]
  if (/trustline|balance is not sufficient|underfunded|insufficient/i.test(raw)) {
    return 'Your wallet needs test USDC first. Add the USDC trustline and ask for funds, then try again.'
  }
  if (/User declined|rejected|denied|cancel/i.test(raw)) return 'You cancelled the request in your wallet.'
  if (/account not found|Account not found/i.test(raw)) return 'This account is not funded on testnet yet.'
  return raw.length > 220 ? raw.slice(0, 220) + '...' : raw
}
