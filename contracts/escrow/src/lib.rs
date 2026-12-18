#![no_std]
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, panic_with_error, token, Address, Env,
};

const TTL_THRESHOLD: u32 = 100_000;
const TTL_EXTEND: u32 = 500_000;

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
    pub cancelled: bool,
    pub completed: bool,
    pub completed_at: u64,
}

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BookingStatus {
    Held,
    Disputed,
    Released,
    Refunded,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Booking {
    pub event_id: u32,
    pub vendor: Address,
    pub amount: i128,
    pub status: BookingStatus,
}

#[contract]
pub struct EscrowContract;

fn load_event(env: &Env, id: u32) -> Event {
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

fn token_client(env: &Env) -> token::Client<'_> {
    let addr: Address = env.storage().instance().get(&DataKey::Token).unwrap();
    token::Client::new(env, &addr)
}

fn next_id(env: &Env, key: DataKey) -> u32 {
    let id: u32 = env.storage().instance().get(&key).unwrap_or(0) + 1;
    env.storage().instance().set(&key, &id);
    id
}

#[contractimpl]
impl EscrowContract {
    pub fn __constructor(env: Env, admin: Address, token: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Token, &token);
    }

    /// Organiser creates an event. Returns the event id.
    pub fn create_event(
        env: Env,
        organiser: Address,
        price: i128,
        capacity: u32,
        event_time: u64,
        dispute_window: u64,
    ) -> u32 {
        organiser.require_auth();
        env.storage().instance().extend_ttl(TTL_THRESHOLD, TTL_EXTEND);
        if price <= 0 || capacity == 0 || dispute_window == 0 {
            panic_with_error!(&env, Error::InvalidInput);
        }
        if event_time <= env.ledger().timestamp() {
            panic_with_error!(&env, Error::InvalidInput);
        }
        let id = next_id(&env, DataKey::EventCount);
        let e = Event {
            organiser,
            price,
            capacity,
            booked: 0,
            event_time,
            dispute_window,
            cancelled: false,
            completed: false,
            completed_at: 0,
        };
        save_event(&env, id, &e);
        id
    }

    /// Vendor reserves a booth and deposits the booth price into escrow.
    pub fn book(env: Env, vendor: Address, event_id: u32) -> u32 {
        vendor.require_auth();
        env.storage().instance().extend_ttl(TTL_THRESHOLD, TTL_EXTEND);
        let mut e = load_event(&env, event_id);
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
            vendor,
            amount: e.price,
            status: BookingStatus::Held,
        };
        save_booking(&env, booking_id, &b);
        booking_id
    }

    /// Organiser cancels the event. Vendors then claim refunds with `refund`.
    pub fn cancel_event(env: Env, event_id: u32) {
        let mut e = load_event(&env, event_id);
        e.organiser.require_auth();
        if e.cancelled || e.completed {
            panic_with_error!(&env, Error::AlreadyDone);
        }
        e.cancelled = true;
        save_event(&env, event_id, &e);
    }

    /// Organiser confirms the event happened. Starts the dispute window.
    /// Must be after event start and before the auto-refund deadline.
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
    }

    /// Vendor disputes a booking during the dispute window. Funds stay locked.
    pub fn raise_dispute(env: Env, booking_id: u32) {
        let mut b = load_booking(&env, booking_id);
        b.vendor.require_auth();
        if b.status != BookingStatus::Held {
            panic_with_error!(&env, Error::WrongStatus);
        }
        let e = load_event(&env, b.event_id);
        if !e.completed {
            panic_with_error!(&env, Error::NotYet);
        }
        if env.ledger().timestamp() >= e.completed_at + e.dispute_window {
            panic_with_error!(&env, Error::WindowClosed);
        }
        b.status = BookingStatus::Disputed;
        save_booking(&env, booking_id, &b);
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
        save_booking(&env, booking_id, &b);
    }

    /// Refund to the vendor if the event was cancelled, or if the organiser
    /// never confirmed completion by the deadline.
    pub fn refund(env: Env, booking_id: u32) {
        let mut b = load_booking(&env, booking_id);
        if b.status != BookingStatus::Held {
            panic_with_error!(&env, Error::WrongStatus);
        }
        let e = load_event(&env, b.event_id);
        let timed_out = !e.completed
            && env.ledger().timestamp() > e.event_time + e.dispute_window;
        if !(e.cancelled || timed_out) {
            panic_with_error!(&env, Error::NotYet);
        }
        token_client(&env).transfer(&env.current_contract_address(), &b.vendor, &b.amount);
        b.status = BookingStatus::Refunded;
        save_booking(&env, booking_id, &b);
    }

    /// Admin settles a disputed booking, paying either the organiser or the vendor.
    pub fn resolve(env: Env, booking_id: u32, pay_organiser: bool) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        let mut b = load_booking(&env, booking_id);
        if b.status != BookingStatus::Disputed {
            panic_with_error!(&env, Error::WrongStatus);
        }
        let e = load_event(&env, b.event_id);
        let contract = env.current_contract_address();
        if pay_organiser {
            token_client(&env).transfer(&contract, &e.organiser, &b.amount);
            b.status = BookingStatus::Released;
        } else {
            token_client(&env).transfer(&contract, &b.vendor, &b.amount);
            b.status = BookingStatus::Refunded;
        }
        save_booking(&env, booking_id, &b);
    }

    pub fn get_event(env: Env, event_id: u32) -> Event {
        load_event(&env, event_id)
    }

    pub fn get_booking(env: Env, booking_id: u32) -> Booking {
        load_booking(&env, booking_id)
    }

    pub fn event_count(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::EventCount).unwrap_or(0)
    }

    pub fn booking_count(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::BookingCount).unwrap_or(0)
    }
}

mod test;