import { explainError } from './chainutil'
import { recordTx } from './events'
import { notify } from './ui'
import { EXPLORER } from './config'

/** Run one wallet-signed action with consistent toasts. Returns the result, or null on failure. */
export async function act(run, { kind, eventId, bookingId, ok }) {
  try {
    notify('Approve the transaction in your wallet.', { sticky: true })
    const r = await run()
    await recordTx(r.hash, kind, eventId, bookingId)
    notify(ok, { type: 'success', link: `${EXPLORER}/tx/${r.hash}` })
    return r
  } catch (e) {
    console.error(`[${kind}]`, e)
    notify(explainError(e), { type: 'error' })
    return null
  }
}
