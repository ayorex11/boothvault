#![no_std]
use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, panic_with_error, token,
    Address, Env,
};

// Storage lifetimes, in ledgers (about 5 seconds each). Data is refreshed to ~145 days
// whenever less than ~58 days remain. The network maximum is about 180 days.
const TTL_THRESHOLD: u32 = 1_000_000;
const TTL_EXTEND: u32 = 2_500_000;
const DAY: u64 = 86_400;
const MAX_DISPUTE_WINDOW: u64 = 30 * DAY; // an organiser cannot lock vendor money for longer
const MAX_BOOKING_AHEAD: u64 = 365 * DAY; // events can be created at most a year ahead
const ADMIN_TIMEOUT: u64 = 30 * DAY; // after this, a vendor can claim back a disputed fee
// "Same date" means the same calendar day in West Africa Time (UTC+1), the pilot market.
const DAY_OFFSET: u64 = 3_600;
const BPS: i128 = 10_000;
const ROYALTY_BPS: i128 = 500; // 5% of resale price to the organiser
const MAX_RESALE_BPS: i128 = 15_000; // resale price capped at 150% of face value

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    NotFound = 1,
    InvalidInput = 2,
    SoldOut = 3,
    EventCancelled = 4,
    NotYet = 5,
    AlreadyDone = 6,
    WrongStatus = 7,
    WindowClosed = 8,
    NotListed = 9,
    PriceChanged = 10,
    NothingToClaim = 11,
    SelfDealing = 12,
    AlreadyBooked = 13,
    TooLate = 14,
    SameDay = 15,
    HostBusy = 16,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Admin,
    Token,
    EventCount,
    BookingCount,
    Event(u32),
    Booking(u32),
    Stats(Address),
    /// Set once a wallet books or buys a booth at an event. Never cleared.
    Slot(u32, Address),
    /// Which booking a wallet holds on a given date (days since 1970, UTC).
    Day(Address, u64),
    /// Which event an organiser hosts on a given date.
    HostDay(Address, u64),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Event {
    pub organiser: Address,
    pub price: i128,
    pub capacity: u32,
    pub booked: u32,
    pub event_time: u64,
    pub dispute_window: u64,
    /// A vendor who cancels at least this many seconds before the event gets 100% back.
    pub full_refund_before: u64,
    /// ...and at least this many seconds before, 50% back. Later than that, no cancelling.
    pub half_refund_before: u64,
    pub bond: i128,
    /// Part of the bond already paid to vendors who won disputes.
    pub bond_slashed: i128,
    pub bond_claimed: bool,
    pub cancelled: bool,
    pub completed: bool,
    pub completed_at: u64,
    pub open_disputes: u32,
    pub penalised: bool,
}

/// On-chain track record of an organiser. The UI turns this into a trust badge.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stats {
    pub events_created: u32,
    pub completed: u32,
    pub cancelled: u32,
    pub lost_disputes: u32,
}

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BookingStatus {
    Held,
    Disputed,
    Released,
    Refunded,
    Cancelled,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Booking {
    pub event_id: u32,
    pub owner: Address,
    pub amount: i128,
    pub status: BookingStatus,
    pub listed: bool,
    pub ask: i128,
    /// Amount paid back to the owner if they cancelled the booking themselves.
    pub refund: i128,
    /// When a dispute was raised (0 if never). Starts the admin's 14-day clock.
    pub disputed_at: u64,
}

// ---- Events for the backend indexer ----

#[contractevent]
pub struct EventCreated {
    #[topic]
    pub event_id: u32,
    pub organiser: Address,
    pub price: i128,
    pub capacity: u32,
    pub bond: i128,
}

#[contractevent]
pub struct Booked {
    #[topic]
    pub event_id: u32,
    pub booking_id: u32,
    pub owner: Address,
}

#[contractevent]
pub struct EventCancelled {
    #[topic]
    pub event_id: u32,
}

#[contractevent]
pub struct Completed {
    #[topic]
    pub event_id: u32,
}

#[contractevent]
pub struct Disputed {
    #[topic]
    pub booking_id: u32,
}

#[contractevent]
pub struct Released {
    #[topic]
    pub booking_id: u32,
}

#[contractevent]
pub struct Refunded {
    #[topic]
    pub booking_id: u32,
    pub amount: i128,
}

#[contractevent]
pub struct Resolved {
    #[topic]
    pub booking_id: u32,
    pub paid_organiser: bool,
}

#[contractevent]
pub struct Listed {
    #[topic]
    pub booking_id: u32,
    pub ask: i128,
}

#[contractevent]
pub struct Delisted {
    #[topic]
    pub booking_id: u32,
}

#[contractevent]
pub struct Sold {
    #[topic]
    pub booking_id: u32,
    pub seller: Address,
    pub buyer: Address,
    pub price: i128,
}

#[contractevent]
pub struct BookingCancelled {
    #[topic]
    pub booking_id: u32,
    pub refund: i128,
    pub fee: i128,
}

#[contractevent]
pub struct BondReclaimed {
    #[topic]
    pub event_id: u32,
    pub amount: i128,
}

#[contract]
pub struct EscrowContract;

// ---- helpers ----

fn load_event(env: &Env, id: u32) -> Event {
    env.storage().instance().extend_ttl(TTL_THRESHOLD, TTL_EXTEND);
    env.storage()
        .persistent()
        .get(&DataKey::Event(id))
        .unwrap_or_else(|| panic_with_error!(env, Error::NotFound))
}

fn save_event(env: &Env, id: u32, e: &Event) {
    let key = DataKey::Event(id);
    env.storage().persistent().set(&key, e);
    env.storage().persistent().extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND);
}

fn load_booking(env: &Env, id: u32) -> Booking {
    env.storage().instance().extend_ttl(TTL_THRESHOLD, TTL_EXTEND);
    env.storage()
        .persistent()
        .get(&DataKey::Booking(id))
        .unwrap_or_else(|| panic_with_error!(env, Error::NotFound))
}

fn save_booking(env: &Env, id: u32, b: &Booking) {
    let key = DataKey::Booking(id);
    env.storage().persistent().set(&key, b);
    env.storage().persistent().extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND);
}

fn load_stats(env: &Env, who: &Address) -> Stats {
    env.storage()
        .persistent()
        .get(&DataKey::Stats(who.clone()))
        .unwrap_or(Stats { events_created: 0, completed: 0, cancelled: 0, lost_disputes: 0 })
}

fn save_stats(env: &Env, who: &Address, s: &Stats) {
    let key = DataKey::Stats(who.clone());
    env.storage().persistent().set(&key, s);
    env.storage().persistent().extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND);
}

fn has_slot(env: &Env, event_id: u32, who: &Address) -> bool {
    env.storage().persistent().has(&DataKey::Slot(event_id, who.clone()))
}

fn take_slot(env: &Env, event_id: u32, who: &Address) {
    let key = DataKey::Slot(event_id, who.clone());
    env.storage().persistent().set(&key, &true);
    env.storage().persistent().extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND);
}

fn day_of(event_time: u64) -> u64 {
    (event_time + DAY_OFFSET) / DAY
}

/// True if this wallet already holds a live booking at another event on the same date.
/// A booking stops counting once it is cancelled, refunded, sold, released, or its event is cancelled.
fn day_blocked(env: &Env, who: &Address, day: u64) -> bool {
    let id: Option<u32> = env.storage().persistent().get(&DataKey::Day(who.clone(), day));
    let Some(id) = id else { return false };
    let booking: Option<Booking> = env.storage().persistent().get(&DataKey::Booking(id));
    let Some(b) = booking else { return false };
    let live = b.status == BookingStatus::Held || b.status == BookingStatus::Disputed;
    b.owner == *who && live && !load_event(env, b.event_id).cancelled
}

fn take_day(env: &Env, who: &Address, day: u64, booking_id: u32) {
    let key = DataKey::Day(who.clone(), day);
    env.storage().persistent().set(&key, &booking_id);
    env.storage().persistent().extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND);
}

/// True if this organiser already hosts a live (not cancelled) event on that date.
fn host_busy(env: &Env, who: &Address, day: u64) -> bool {
    let id: Option<u32> = env.storage().persistent().get(&DataKey::HostDay(who.clone(), day));
    let Some(id) = id else { return false };
    let event: Option<Event> = env.storage().persistent().get(&DataKey::Event(id));
    matches!(event, Some(e) if !e.cancelled)
}

fn take_host_day(env: &Env, who: &Address, day: u64, event_id: u32) {
    let key = DataKey::HostDay(who.clone(), day);
    env.storage().persistent().set(&key, &event_id);
    env.storage().persistent().extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND);
}

fn token_client(env: &Env) -> token::Client<'_> {
    let addr: Address = env.storage().instance().get(&DataKey::Token).unwrap();
    token::Client::new(env, &addr)
}

fn next_id(env: &Env, key: DataKey) -> u32 {
    let id: u32 = env.storage().instance().get(&key).unwrap_or(0) + 1;
    env.storage().instance().set(&key, &id);
    id
}

/// Each booking's share of the organiser bond when the event fails.
/// Bookings close at event_time, so `booked` is final by the time this is used.
fn bond_share(e: &Event) -> i128 {
    if e.booked == 0 {
        0
    } else {
        e.bond / (e.booked as i128)
    }
}

fn timed_out(env: &Env, e: &Event) -> bool {
    !e.completed && env.ledger().timestamp() > e.event_time.saturating_add(e.dispute_window)
}

#[contractimpl]
impl EscrowContract {
    pub fn __constructor(env: Env, admin: Address, token: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Token, &token);
    }

    /// Organiser creates an event and stakes a bond (can be 0).
    pub fn create_event(
        env: Env,
        organiser: Address,
        price: i128,
        capacity: u32,
        event_time: u64,
        dispute_window: u64,
        bond: i128,
        full_refund_before: u64,
        half_refund_before: u64,
    ) -> u32 {
        organiser.require_auth();
        env.storage().instance().extend_ttl(TTL_THRESHOLD, TTL_EXTEND);
        if price <= 0 || capacity == 0 || dispute_window == 0 || bond < 0 || half_refund_before > full_refund_before {
            panic_with_error!(&env, Error::InvalidInput);
        }
        if event_time <= env.ledger().timestamp() {
            panic_with_error!(&env, Error::InvalidInput);
        }
        if dispute_window > MAX_DISPUTE_WINDOW || event_time > env.ledger().timestamp() + MAX_BOOKING_AHEAD {
            panic_with_error!(&env, Error::InvalidInput);
        }
        // One event per organiser per date. Checked before any money moves.
        let host_day = day_of(event_time);
        if host_busy(&env, &organiser, host_day) {
            panic_with_error!(&env, Error::HostBusy);
        }
        if bond > 0 {
            token_client(&env).transfer(&organiser, &env.current_contract_address(), &bond);
        }
        let id = next_id(&env, DataKey::EventCount);
        let e = Event {
            organiser: organiser.clone(),
            price,
            capacity,
            booked: 0,
            event_time,
            dispute_window,
            full_refund_before,
            half_refund_before,
            bond,
            bond_slashed: 0,
            bond_claimed: false,
            cancelled: false,
            completed: false,
            completed_at: 0,
            open_disputes: 0,
            penalised: false,
        };
        save_event(&env, id, &e);
        take_host_day(&env, &organiser, host_day, id);
        let mut s = load_stats(&env, &organiser);
        s.events_created += 1;
        save_stats(&env, &organiser, &s);
        EventCreated { event_id: id, organiser, price, capacity, bond }.publish(&env);
        id
    }

    /// Vendor reserves a booth and deposits the booth price into escrow.
    pub fn book(env: Env, vendor: Address, event_id: u32) -> u32 {
        vendor.require_auth();
        env.storage().instance().extend_ttl(TTL_THRESHOLD, TTL_EXTEND);
        let mut e = load_event(&env, event_id);
        if vendor == e.organiser {
            panic_with_error!(&env, Error::SelfDealing);
        }
        if has_slot(&env, event_id, &vendor) {
            panic_with_error!(&env, Error::AlreadyBooked);
        }
        let day = day_of(e.event_time);
        if day_blocked(&env, &vendor, day) {
            panic_with_error!(&env, Error::SameDay);
        }
        if e.cancelled {
            panic_with_error!(&env, Error::EventCancelled);
        }
        if env.ledger().timestamp() >= e.event_time {
            panic_with_error!(&env, Error::WindowClosed);
        }
        if e.booked >= e.capacity {
            panic_with_error!(&env, Error::SoldOut);
        }
        token_client(&env).transfer(&vendor, &env.current_contract_address(), &e.price);
        e.booked += 1;
        save_event(&env, event_id, &e);

        let booking_id = next_id(&env, DataKey::BookingCount);
        let b = Booking {
            event_id,
            owner: vendor.clone(),
            amount: e.price,
            status: BookingStatus::Held,
            listed: false,
            ask: 0,
            refund: 0,
            disputed_at: 0,
        };
        save_booking(&env, booking_id, &b);
        take_slot(&env, event_id, &b.owner);
        take_day(&env, &b.owner, day, booking_id);
        Booked { event_id, booking_id, owner: vendor }.publish(&env);
        booking_id
    }

    /// Organiser cancels. If vendors had booked, the organiser is penalised and
    /// the bond is shared among bookings when they refund.
    pub fn cancel_event(env: Env, event_id: u32) {
        let mut e = load_event(&env, event_id);
        e.organiser.require_auth();
        if e.cancelled || e.completed {
            panic_with_error!(&env, Error::AlreadyDone);
        }
        e.cancelled = true;
        if e.booked > 0 && !e.penalised {
            e.penalised = true;
            let mut s = load_stats(&env, &e.organiser);
            s.cancelled += 1;
            save_stats(&env, &e.organiser, &s);
        }
        save_event(&env, event_id, &e);
        EventCancelled { event_id }.publish(&env);
    }

    /// Organiser confirms the event happened. Starts the dispute window.
    pub fn confirm_completion(env: Env, event_id: u32) {
        let mut e = load_event(&env, event_id);
        e.organiser.require_auth();
        if e.cancelled {
            panic_with_error!(&env, Error::EventCancelled);
        }
        if e.completed {
            panic_with_error!(&env, Error::AlreadyDone);
        }
        let now = env.ledger().timestamp();
        if now < e.event_time {
            panic_with_error!(&env, Error::NotYet);
        }
        if now > e.event_time + e.dispute_window {
            panic_with_error!(&env, Error::WindowClosed);
        }
        e.completed = true;
        e.completed_at = now;
        save_event(&env, event_id, &e);
        // An event nobody booked proves nothing, so it earns no trust credit.
        if e.booked > 0 {
            let mut s = load_stats(&env, &e.organiser);
            s.completed += 1;
            save_stats(&env, &e.organiser, &s);
        }
        Completed { event_id }.publish(&env);
    }

    /// The booking owner cancels before the event. How much comes back depends on
    /// how early: full, half, or not at all (then they can resell instead). Any part
    /// not refunded is paid to the organiser as a cancellation fee. The booth is freed.
    pub fn cancel_booking(env: Env, booking_id: u32) {
        let mut b = load_booking(&env, booking_id);
        b.owner.require_auth();
        if b.status != BookingStatus::Held {
            panic_with_error!(&env, Error::WrongStatus);
        }
        let mut e = load_event(&env, b.event_id);
        if e.cancelled {
            panic_with_error!(&env, Error::EventCancelled);
        }
        let now = env.ledger().timestamp();
        if now >= e.event_time {
            panic_with_error!(&env, Error::WindowClosed);
        }
        let remaining = e.event_time - now;
        let refund = if remaining >= e.full_refund_before {
            b.amount
        } else if remaining >= e.half_refund_before {
            b.amount / 2
        } else {
            panic_with_error!(&env, Error::TooLate)
        };
        let fee = b.amount - refund;
        let tc = token_client(&env);
        let contract = env.current_contract_address();
        if refund > 0 {
            tc.transfer(&contract, &b.owner, &refund);
        }
        if fee > 0 {
            tc.transfer(&contract, &e.organiser, &fee);
        }
        e.booked -= 1;
        save_event(&env, b.event_id, &e);
        b.status = BookingStatus::Cancelled;
        b.refund = refund;
        b.listed = false;
        b.ask = 0;
        save_booking(&env, booking_id, &b);
        BookingCancelled { booking_id, refund, fee }.publish(&env);
    }

    /// Current booking owner disputes during the window. Funds stay locked.
    pub fn raise_dispute(env: Env, booking_id: u32) {
        let mut b = load_booking(&env, booking_id);
        b.owner.require_auth();
        if b.status != BookingStatus::Held {
            panic_with_error!(&env, Error::WrongStatus);
        }
        let mut e = load_event(&env, b.event_id);
        if !e.completed {
            panic_with_error!(&env, Error::NotYet);
        }
        if env.ledger().timestamp() >= e.completed_at + e.dispute_window {
            panic_with_error!(&env, Error::WindowClosed);
        }
        b.status = BookingStatus::Disputed;
        b.disputed_at = env.ledger().timestamp();
        b.listed = false;
        b.ask = 0;
        e.open_disputes += 1;
        save_event(&env, b.event_id, &e);
        save_booking(&env, booking_id, &b);
        Disputed { booking_id }.publish(&env);
    }

    /// If the admin has not ruled within 30 days, the vendor can take their fee back.
    /// No bond share is paid, because nobody judged the case.
    pub fn claim_stale_dispute(env: Env, booking_id: u32) {
        let mut b = load_booking(&env, booking_id);
        b.owner.require_auth();
        if b.status != BookingStatus::Disputed {
            panic_with_error!(&env, Error::WrongStatus);
        }
        if env.ledger().timestamp() < b.disputed_at + ADMIN_TIMEOUT {
            panic_with_error!(&env, Error::NotYet);
        }
        let mut e = load_event(&env, b.event_id);
        token_client(&env).transfer(&env.current_contract_address(), &b.owner, &b.amount);
        b.status = BookingStatus::Refunded;
        e.open_disputes -= 1;
        save_event(&env, b.event_id, &e);
        save_booking(&env, booking_id, &b);
        Refunded { booking_id, amount: b.amount }.publish(&env);
    }

    /// Anyone can trigger payout to the organiser once the window has passed
    /// with no dispute.
    pub fn release(env: Env, booking_id: u32) {
        let mut b = load_booking(&env, booking_id);
        if b.status != BookingStatus::Held {
            panic_with_error!(&env, Error::WrongStatus);
        }
        let e = load_event(&env, b.event_id);
        if !e.completed {
            panic_with_error!(&env, Error::NotYet);
        }
        if env.ledger().timestamp() < e.completed_at + e.dispute_window {
            panic_with_error!(&env, Error::NotYet);
        }
        token_client(&env).transfer(&env.current_contract_address(), &e.organiser, &b.amount);
        b.status = BookingStatus::Released;
        b.listed = false;
        b.ask = 0;
        save_booking(&env, booking_id, &b);
        Released { booking_id }.publish(&env);
    }

    /// Refund when the event was cancelled or the organiser never confirmed.
    /// The owner receives the booth price plus an equal share of the bond.
    pub fn refund(env: Env, booking_id: u32) {
        let mut b = load_booking(&env, booking_id);
        if b.status != BookingStatus::Held {
            panic_with_error!(&env, Error::WrongStatus);
        }
        let mut e = load_event(&env, b.event_id);
        let to = timed_out(&env, &e);
        if !(e.cancelled || to) {
            panic_with_error!(&env, Error::NotYet);
        }
        if to && !e.penalised {
            e.penalised = true;
            save_event(&env, b.event_id, &e);
            let mut s = load_stats(&env, &e.organiser);
            s.cancelled += 1;
            save_stats(&env, &e.organiser, &s);
        }
        let payout = b.amount + bond_share(&e);
        token_client(&env).transfer(&env.current_contract_address(), &b.owner, &payout);
        b.status = BookingStatus::Refunded;
        b.listed = false;
        b.ask = 0;
        save_booking(&env, booking_id, &b);
        Refunded { booking_id, amount: payout }.publish(&env);
    }

    /// Admin settles a disputed booking.
    pub fn resolve(env: Env, booking_id: u32, pay_organiser: bool) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        let mut b = load_booking(&env, booking_id);
        if b.status != BookingStatus::Disputed {
            panic_with_error!(&env, Error::WrongStatus);
        }
        let mut e = load_event(&env, b.event_id);
        let contract = env.current_contract_address();
        if pay_organiser {
            token_client(&env).transfer(&contract, &e.organiser, &b.amount);
            b.status = BookingStatus::Released;
        } else {
            // The vendor wins: refund plus an equal share of the organiser's bond.
            let left = e.bond - e.bond_slashed;
            // Capped at one booth fee so the penalty stays proportionate to the harm.
            let mut share = bond_share(&e);
            if share > e.price {
                share = e.price;
            }
            if share > left {
                share = left;
            }
            e.bond_slashed += share;
            token_client(&env).transfer(&contract, &b.owner, &(b.amount + share));
            b.status = BookingStatus::Refunded;
            let mut s = load_stats(&env, &e.organiser);
            s.lost_disputes += 1;
            save_stats(&env, &e.organiser, &s);
        }
        e.open_disputes -= 1;
        save_event(&env, b.event_id, &e);
        save_booking(&env, booking_id, &b);
        Resolved { booking_id, paid_organiser: pay_organiser }.publish(&env);
    }

    /// Organiser takes their bond back after a clean event, or if nobody booked.
    pub fn reclaim_bond(env: Env, event_id: u32) {
        let mut e = load_event(&env, event_id);
        e.organiser.require_auth();
        let back = e.bond - e.bond_slashed;
        if back <= 0 || e.bond_claimed {
            panic_with_error!(&env, Error::NothingToClaim);
        }
        let now = env.ledger().timestamp();
        let ok = if e.completed {
            now >= e.completed_at + e.dispute_window && e.open_disputes == 0
        } else if e.cancelled || timed_out(&env, &e) {
            e.booked == 0
        } else {
            false
        };
        if !ok {
            panic_with_error!(&env, Error::NotYet);
        }
        token_client(&env).transfer(&env.current_contract_address(), &e.organiser, &back);
        e.bond_claimed = true;
        save_event(&env, event_id, &e);
        BondReclaimed { event_id, amount: back }.publish(&env);
    }

    // ---- tradeable bookings ----

    /// Owner lists a held booking for resale. Price is capped at 150% of face value.
    pub fn list_booking(env: Env, booking_id: u32, ask: i128) {
        let mut b = load_booking(&env, booking_id);
        b.owner.require_auth();
        if b.status != BookingStatus::Held {
            panic_with_error!(&env, Error::WrongStatus);
        }
        let e = load_event(&env, b.event_id);
        if e.cancelled {
            panic_with_error!(&env, Error::EventCancelled);
        }
        if env.ledger().timestamp() >= e.event_time {
            panic_with_error!(&env, Error::WindowClosed);
        }
        if ask <= 0 || ask > b.amount * MAX_RESALE_BPS / BPS {
            panic_with_error!(&env, Error::InvalidInput);
        }
        b.listed = true;
        b.ask = ask;
        save_booking(&env, booking_id, &b);
        Listed { booking_id, ask }.publish(&env);
    }

    pub fn delist_booking(env: Env, booking_id: u32) {
        let mut b = load_booking(&env, booking_id);
        b.owner.require_auth();
        if !b.listed {
            panic_with_error!(&env, Error::NotListed);
        }
        b.listed = false;
        b.ask = 0;
        save_booking(&env, booking_id, &b);
        Delisted { booking_id }.publish(&env);
    }

    /// Buy a listed booking. Escrowed funds stay put; only ownership moves.
    /// The buyer pays the seller, minus a 5% royalty to the organiser.
    pub fn buy_booking(env: Env, buyer: Address, booking_id: u32, max_price: i128) {
        buyer.require_auth();
        let mut b = load_booking(&env, booking_id);
        if b.status != BookingStatus::Held || !b.listed {
            panic_with_error!(&env, Error::NotListed);
        }
        if b.ask > max_price {
            panic_with_error!(&env, Error::PriceChanged);
        }
        if buyer == b.owner {
            panic_with_error!(&env, Error::InvalidInput);
        }
        let e = load_event(&env, b.event_id);
        if buyer == e.organiser {
            panic_with_error!(&env, Error::SelfDealing);
        }
        if has_slot(&env, b.event_id, &buyer) {
            panic_with_error!(&env, Error::AlreadyBooked);
        }
        if day_blocked(&env, &buyer, day_of(e.event_time)) {
            panic_with_error!(&env, Error::SameDay);
        }
        if e.cancelled {
            panic_with_error!(&env, Error::EventCancelled);
        }
        if env.ledger().timestamp() >= e.event_time {
            panic_with_error!(&env, Error::WindowClosed);
        }
        let price = b.ask;
        let royalty = price * ROYALTY_BPS / BPS;
        let tc = token_client(&env);
        if royalty > 0 {
            tc.transfer(&buyer, &e.organiser, &royalty);
        }
        tc.transfer(&buyer, &b.owner, &(price - royalty));
        let seller = b.owner.clone();
        b.owner = buyer.clone();
        b.listed = false;
        b.ask = 0;
        save_booking(&env, booking_id, &b);
        take_slot(&env, b.event_id, &buyer);
        take_day(&env, &buyer, day_of(e.event_time), booking_id);
        Sold { booking_id, seller, buyer, price }.publish(&env);
    }

    // ---- views ----

    pub fn get_event(env: Env, event_id: u32) -> Event {
        load_event(&env, event_id)
    }

    pub fn get_booking(env: Env, booking_id: u32) -> Booking {
        load_booking(&env, booking_id)
    }

    /// True if this wallet has ever booked or bought a booth at the event.
    pub fn has_booth(env: Env, event_id: u32, who: Address) -> bool {
        has_slot(&env, event_id, &who)
    }

    /// True if this organiser already hosts a live event on the date of `event_time`.
    pub fn hosting_that_day(env: Env, who: Address, event_time: u64) -> bool {
        host_busy(&env, &who, day_of(event_time))
    }

    /// True if this wallet already holds a live booking on the date of `event_time`.
    pub fn booked_that_day(env: Env, who: Address, event_time: u64) -> bool {
        day_blocked(&env, &who, day_of(event_time))
    }

    pub fn get_stats(env: Env, organiser: Address) -> Stats {
        load_stats(&env, &organiser)
    }

    pub fn event_count(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::EventCount).unwrap_or(0)
    }

    pub fn booking_count(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::BookingCount).unwrap_or(0)
    }
}

mod test;