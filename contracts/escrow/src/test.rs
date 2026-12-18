#![cfg(test)]
use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger as _},
    token, Address, Env,
};

const PRICE: i128 = 100;
const EVENT_TIME: u64 = 2_000;
const WINDOW: u64 = 500;

struct Ctx {
    env: Env,
    client: EscrowContractClient<'static>,
    token: Address,
    organiser: Address,
    vendor: Address,
}

fn set_time(env: &Env, t: u64) {
    env.ledger().with_mut(|l| l.timestamp = t);
}

fn bal(ctx: &Ctx, who: &Address) -> i128 {
    token::Client::new(&ctx.env, &ctx.token).balance(who)
}

fn setup() -> Ctx {
    let env = Env::default();
    env.mock_all_auths();
    set_time(&env, 1_000);

    let admin = Address::generate(&env);
    let organiser = Address::generate(&env);
    let vendor = Address::generate(&env);

    let sac = env.register_stellar_asset_contract_v2(Address::generate(&env));
    let token = sac.address();
    token::StellarAssetClient::new(&env, &token).mint(&vendor, &1_000);

    let id = env.register(EscrowContract, (admin, token.clone()));
    let client = EscrowContractClient::new(&env, &id);
    Ctx { env, client, token, organiser, vendor }
}

fn create(ctx: &Ctx, capacity: u32) -> u32 {
    ctx.client
        .create_event(&ctx.organiser, &PRICE, &capacity, &EVENT_TIME, &WINDOW)
}

#[test]
fn happy_path_release_after_window() {
    let ctx = setup();
    let ev = create(&ctx, 5);
    let bk = ctx.client.book(&ctx.vendor, &ev);
    assert_eq!(bal(&ctx, &ctx.vendor), 900);

    set_time(&ctx.env, EVENT_TIME + 10);
    ctx.client.confirm_completion(&ev);

    // too early: window still open
    assert!(ctx.client.try_release(&bk).is_err());

    set_time(&ctx.env, EVENT_TIME + 10 + WINDOW);
    ctx.client.release(&bk);
    assert_eq!(bal(&ctx, &ctx.organiser), PRICE);
    assert_eq!(ctx.client.get_booking(&bk).status, BookingStatus::Released);

    // cannot release twice
    assert!(ctx.client.try_release(&bk).is_err());
}

#[test]
fn cancel_then_refund() {
    let ctx = setup();
    let ev = create(&ctx, 5);
    let bk = ctx.client.book(&ctx.vendor, &ev);

    // cannot refund a live event
    assert!(ctx.client.try_refund(&bk).is_err());

    ctx.client.cancel_event(&ev);
    ctx.client.refund(&bk);
    assert_eq!(bal(&ctx, &ctx.vendor), 1_000);
    assert_eq!(ctx.client.get_booking(&bk).status, BookingStatus::Refunded);
}

#[test]
fn dispute_locks_funds_and_admin_refunds_vendor() {
    let ctx = setup();
    let ev = create(&ctx, 5);
    let bk = ctx.client.book(&ctx.vendor, &ev);

    set_time(&ctx.env, EVENT_TIME + 10);
    ctx.client.confirm_completion(&ev);
    ctx.client.raise_dispute(&bk);

    // even after the window, a disputed booking cannot be released
    set_time(&ctx.env, EVENT_TIME + 10 + WINDOW + 1);
    assert!(ctx.client.try_release(&bk).is_err());
    assert_eq!(bal(&ctx, &ctx.organiser), 0);

    ctx.client.resolve(&bk, &false);
    assert_eq!(bal(&ctx, &ctx.vendor), 1_000);
    assert_eq!(ctx.client.get_booking(&bk).status, BookingStatus::Refunded);
}

#[test]
fn dispute_resolved_in_favour_of_organiser() {
    let ctx = setup();
    let ev = create(&ctx, 5);
    let bk = ctx.client.book(&ctx.vendor, &ev);

    set_time(&ctx.env, EVENT_TIME + 10);
    ctx.client.confirm_completion(&ev);
    ctx.client.raise_dispute(&bk);
    ctx.client.resolve(&bk, &true);
    assert_eq!(bal(&ctx, &ctx.organiser), PRICE);
}

#[test]
fn cannot_dispute_after_window() {
    let ctx = setup();
    let ev = create(&ctx, 5);
    let bk = ctx.client.book(&ctx.vendor, &ev);

    set_time(&ctx.env, EVENT_TIME + 10);
    ctx.client.confirm_completion(&ev);
    set_time(&ctx.env, EVENT_TIME + 10 + WINDOW);
    assert!(ctx.client.try_raise_dispute(&bk).is_err());
}

#[test]
fn auto_refund_if_organiser_never_confirms() {
    let ctx = setup();
    let ev = create(&ctx, 5);
    let bk = ctx.client.book(&ctx.vendor, &ev);

    set_time(&ctx.env, EVENT_TIME + WINDOW);
    assert!(ctx.client.try_refund(&bk).is_err());

    set_time(&ctx.env, EVENT_TIME + WINDOW + 1);
    ctx.client.refund(&bk);
    assert_eq!(bal(&ctx, &ctx.vendor), 1_000);

    // organiser can no longer confirm after the deadline
    assert!(ctx.client.try_confirm_completion(&ev).is_err());
}

#[test]
fn sold_out_and_booking_closed() {
    let ctx = setup();
    let ev = create(&ctx, 1);
    ctx.client.book(&ctx.vendor, &ev);
    assert!(ctx.client.try_book(&ctx.vendor, &ev).is_err());

    let ev2 = create(&ctx, 5);
    set_time(&ctx.env, EVENT_TIME);
    assert!(ctx.client.try_book(&ctx.vendor, &ev2).is_err());
}

#[test]
fn cannot_confirm_before_event() {
    let ctx = setup();
    let ev = create(&ctx, 5);
    assert!(ctx.client.try_confirm_completion(&ev).is_err());
}