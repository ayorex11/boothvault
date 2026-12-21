import { rpc, Contract, TransactionBuilder, BASE_FEE, scValToNative } from '@stellar/stellar-sdk'
import { RPC_URL, CONTRACT_ID, NETWORK_PASSPHRASE, READ_ACCOUNT } from './config'
import { getKit } from './wallet'
import { A, toUnits } from './chainutil'

const server = new rpc.Server(RPC_URL)
const contract = new Contract(CONTRACT_ID)

function build(account, method, args) {
  return new TransactionBuilder(account, { fee: BASE_FEE, networkPassphrase: NETWORK_PASSPHRASE })
    .addOperation(contract.call(method, ...args))
    .setTimeout(60)
    .build()
}

let readAccount
/** Simulate a read-only call. Costs nothing and needs no wallet. */
async function read(method, args = []) {
  readAccount ||= await server.getAccount(READ_ACCOUNT)
  const sim = await server.simulateTransaction(build(readAccount, method, args))
  if (rpc.Api.isSimulationError(sim)) throw new Error(sim.error)
  return sim.result ? scValToNative(sim.result.retval) : undefined
}

async function ensureSigner(address) {
  const { StellarWalletsKit } = await getKit()
  try {
    const { address: a } = await StellarWalletsKit.getAddress()
    if (a === address) return
  } catch { /* no wallet selected yet, ask below */ }
  const { address: a } = await StellarWalletsKit.authModal()
  if (a !== address) throw new Error('Please pick the same wallet you signed in with.')
}

/** Build, simulate, sign in the wallet, submit, and wait for the result. */
export async function write(method, source, args) {
  await ensureSigner(source)
  const { StellarWalletsKit } = await getKit()
  const account = await server.getAccount(source)
  const prepared = await server.prepareTransaction(build(account, method, args))
  const { signedTxXdr } = await StellarWalletsKit.signTransaction(prepared.toXDR(), {
    networkPassphrase: NETWORK_PASSPHRASE,
    address: source,
  })
  const signed = TransactionBuilder.fromXDR(signedTxXdr, NETWORK_PASSPHRASE)
  const sent = await server.sendTransaction(signed)
  if (sent.status === 'ERROR' || sent.status === 'TRY_AGAIN_LATER') throw new Error('The network could not accept the transaction right now. Please try again.')
  const done = await server.pollTransaction(sent.hash, { attempts: 40 })
  if (done.status !== 'SUCCESS') throw new Error(`Transaction failed on-chain (${done.status}).`)
  return { hash: sent.hash, value: done.returnValue ? scValToNative(done.returnValue) : undefined }
}

// ---------- normalisers: BigInt/enum values become plain JS ----------
const num = (x) => Number(x)
export function normEvent(c) {
  return {
    organiser: c.organiser,
    price: BigInt(c.price),
    bond: BigInt(c.bond),
    bondSlashed: BigInt(c.bond_slashed),
    capacity: num(c.capacity),
    booked: num(c.booked),
    eventTime: num(c.event_time),
    disputeWindow: num(c.dispute_window),
    cancelled: !!c.cancelled,
    completed: !!c.completed,
    completedAt: num(c.completed_at),
    openDisputes: num(c.open_disputes),
    bondClaimed: !!c.bond_claimed,
    fullRefundBefore: num(c.full_refund_before),
    halfRefundBefore: num(c.half_refund_before),
  }
}
const statusName = (s) => (Array.isArray(s) ? s[0] : s)
export function normBooking(id, c) {
  return {
    id,
    eventId: num(c.event_id),
    owner: c.owner,
    amount: BigInt(c.amount),
    status: statusName(c.status),
    listed: !!c.listed,
    ask: BigInt(c.ask),
    refund: BigInt(c.refund),
    disputedAt: num(c.disputed_at),
  }
}

// ---------- reads ----------
export const getEvent = async (id) => normEvent(await read('get_event', [A.u32(id)]))
export const getBooking = async (id) => normBooking(id, await read('get_booking', [A.u32(id)]))
export async function getStats(addr) {
  const s = await read('get_stats', [A.addr(addr)])
  return { eventsCreated: num(s.events_created), completed: num(s.completed), cancelled: num(s.cancelled), lostDisputes: num(s.lost_disputes) }
}
export const hasBooth = async (eventId, who) => Boolean(await read('has_booth', [A.u32(eventId), A.addr(who)]))
export const bookedThatDay = async (who, eventTime) => Boolean(await read('booked_that_day', [A.addr(who), A.u64(eventTime)]))
export const hostingThatDay = async (who, eventTime) => Boolean(await read('hosting_that_day', [A.addr(who), A.u64(eventTime)]))
export const eventCount = async () => num(await read('event_count'))
export const bookingCount = async () => num(await read('booking_count'))

// ---------- writes (each opens the wallet to sign) ----------
export const createEvent = (who, p) =>
  write('create_event', who, [
    A.addr(who), A.i128(toUnits(p.price)), A.u32(p.capacity),
    A.u64(p.eventTime), A.u64(p.disputeWindow), A.i128(toUnits(p.bond)),
    A.u64(p.fullBefore), A.u64(p.halfBefore),
  ])
export const book = (who, eventId) => write('book', who, [A.addr(who), A.u32(eventId)])

// ---------- more writes ----------
const id32 = (n) => A.u32(n)
export const confirmCompletion = (who, eventId) => write('confirm_completion', who, [id32(eventId)])
export const cancelEvent = (who, eventId) => write('cancel_event', who, [id32(eventId)])
export const reclaimBond = (who, eventId) => write('reclaim_bond', who, [id32(eventId)])
export const release = (who, bookingId) => write('release', who, [id32(bookingId)])
export const refund = (who, bookingId) => write('refund', who, [id32(bookingId)])
export const cancelBooking = (who, bookingId) => write('cancel_booking', who, [id32(bookingId)])
export const claimStaleDispute = (who, bookingId) => write('claim_stale_dispute', who, [id32(bookingId)])
export const raiseDispute = (who, bookingId) => write('raise_dispute', who, [id32(bookingId)])
export const listBooking = (who, bookingId, ask) => write('list_booking', who, [id32(bookingId), A.i128(toUnits(ask))])
export const delistBooking = (who, bookingId) => write('delist_booking', who, [id32(bookingId)])
export const buyBooking = (who, bookingId, maxPrice) => write('buy_booking', who, [A.addr(who), id32(bookingId), A.i128(maxPrice)])
export const resolve = (who, bookingId, payOrganiser) => write('resolve', who, [id32(bookingId), A.bool(payOrganiser)])
