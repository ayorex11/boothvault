#![cfg(test)]
use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger as _},
    token, Address, Env,
};

const PRICE: i128 = 100;
const BOND: i128 = 200;
const EVENT_TIME: u64 = 2_000;
const WINDOW: u64 = 500;

struct Ctx {
    env: Env,
    client: EscrowContractClient<'static>,
    token: Address,
    organiser: Address,
    vendor: Address,
    buyer: Address,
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
    let buyer = Address::generate(&env);

    let sac = env.register_stellar_asset_contract_v2(Address::generate(&env));
    let token = sac.address();
    let sac_client = token::StellarAssetClient::new(&env, &token);
    sac_client.mint(&vendor, &1_000);
    sac_client.mint(&organiser, &1_000);
    sac_client.mint(&buyer, &1_000);

    let id = env.register(EscrowContract, (admin, token.clone()));
    let client = EscrowContractClient::new(&env, &id);
    Ctx { env, client, token, organiser, vendor, buyer }
}

fn create(ctx: &Ctx, capacity: u32, bond: i128) -> u32 {
    ctx.client
        .create_event(&ctx.organiser, &PRICE, &capacity, &EVENT_TIME, &WINDOW, &bond)
}

#[test]
fn happy_path_release_and_bond_back() {
    let ctx = setup();
    let ev = create(&ctx, 5, BOND);
    assert_eq!(bal(&ctx, &ctx.organiser), 800);
    let bk = ctx.client.book(&ctx.vendor, &ev);
    assert_eq!(bal(&ctx, &ctx.vendor), 900);

    set_time(&ctx.env, EVENT_TIME + 10);
    ctx.client.confirm_completion(&ev);
    assert!(ctx.client.try_release(&bk).is_err());
    assert!(ctx.client.try_reclaim_bond(&ev).is_err());

    set_time(&ctx.env, EVENT_TIME + 10 + WINDOW);
    ctx.client.release(&bk);
    assert_eq!(bal(&ctx, &ctx.organiser), 900);
    ctx.client.reclaim_bond(&ev);
    assert_eq!(bal(&ctx, &ctx.organiser), 1_100);
    assert!(ctx.client.try_release(&bk).is_err());
    assert!(ctx.client.try_reclaim_bond(&ev).is_err());

    let s = ctx.client.get_stats(&ctx.organiser);
    assert_eq!(s.completed, 1);
    assert_eq!(s.cancelled, 0);
}

#[test]
fn cancel_pays_refund_plus_bond() {
    let ctx = setup();
    let ev = create(&ctx, 5, BOND);
    let bk = ctx.client.book(&ctx.vendor, &ev);

    assert!(ctx.client.try_refund(&bk).is_err());
    ctx.client.cancel_event(&ev);
    ctx.client.refund(&bk);
    // 900 left after booking, then price (100) + whole bond (200) back
    assert_eq!(bal(&ctx, &ctx.vendor), 1_200);
    assert_eq!(bal(&ctx, &ctx.organiser), 800);
    assert_eq!(ctx.client.get_stats(&ctx.organiser).cancelled, 1);
    // bond is gone, organiser cannot also take it
    assert!(ctx.client.try_reclaim_bond(&ev).is_err());
}

#[test]
fn cancel_with_no_bookings_returns_bond_and_no_penalty() {
    let ctx = setup();
    let ev = create(&ctx, 5, BOND);
    ctx.client.cancel_event(&ev);
    ctx.client.reclaim_bond(&ev);
    assert_eq!(bal(&ctx, &ctx.organiser), 1_000);
    assert_eq!(ctx.client.get_stats(&ctx.organiser).cancelled, 0);
}

#[test]
fn timeout_refund_pays_bond_share() {
    let ctx = setup();
    let ev = create(&ctx, 5, BOND);
    let bk = ctx.client.book(&ctx.vendor, &ev);

    set_time(&ctx.env, EVENT_TIME + WINDOW);
    assert!(ctx.client.try_refund(&bk).is_err());

    set_time(&ctx.env, EVENT_TIME + WINDOW + 1);
    ctx.client.refund(&bk);
    assert_eq!(bal(&ctx, &ctx.vendor), 1_200);
    assert_eq!(ctx.client.get_stats(&ctx.organiser).cancelled, 1);
    assert!(ctx.client.try_confirm_completion(&ev).is_err());
}

#[test]
fn dispute_blocks_release_and_bond_until_resolved() {
    let ctx = setup();
    let ev = create(&ctx, 5, 100);
    let bk = ctx.client.book(&ctx.vendor, &ev);

    set_time(&ctx.env, EVENT_TIME + 10);
    ctx.client.confirm_completion(&ev);
    ctx.client.raise_dispute(&bk);

    set_time(&ctx.env, EVENT_TIME + 10 + WINDOW + 1);
    assert!(ctx.client.try_release(&bk).is_err());
    assert!(ctx.client.try_reclaim_bond(&ev).is_err());

    ctx.client.resolve(&bk, &false);
    assert_eq!(bal(&ctx, &ctx.vendor), 1_000);
    assert_eq!(ctx.client.get_booking(&bk).status, BookingStatus::Refunded);
    assert_eq!(ctx.client.get_stats(&ctx.organiser).lost_disputes, 1);

    ctx.client.reclaim_bond(&ev);
    assert_eq!(bal(&ctx, &ctx.organiser), 1_000);
}

#[test]
fn dispute_resolved_in_favour_of_organiser() {
    let ctx = setup();
    let ev = create(&ctx, 5, 0);
    let bk = ctx.client.book(&ctx.vendor, &ev);

    set_time(&ctx.env, EVENT_TIME + 10);
    ctx.client.confirm_completion(&ev);
    ctx.client.raise_dispute(&bk);
    ctx.client.resolve(&bk, &true);
    assert_eq!(bal(&ctx, &ctx.organiser), 1_100);
    assert_eq!(ctx.client.get_stats(&ctx.organiser).lost_disputes, 0);
}

#[test]
fn cannot_dispute_after_window() {
    let ctx = setup();
    let ev = create(&ctx, 5, 0);
    let bk = ctx.client.book(&ctx.vendor, &ev);

    set_time(&ctx.env, EVENT_TIME + 10);
    ctx.client.confirm_completion(&ev);
    set_time(&ctx.env, EVENT_TIME + 10 + WINDOW);
    assert!(ctx.client.try_raise_dispute(&bk).is_err());
}

#[test]
fn sold_out_and_booking_closed() {
    let ctx = setup();
    let ev = create(&ctx, 1, 0);
    ctx.client.book(&ctx.vendor, &ev);
    assert!(ctx.client.try_book(&ctx.vendor, &ev).is_err());

    let ev2 = create(&ctx, 5, 0);
    set_time(&ctx.env, EVENT_TIME);
    assert!(ctx.client.try_book(&ctx.vendor, &ev2).is_err());
}

#[test]
fn cannot_confirm_before_event() {
    let ctx = setup();
    let ev = create(&ctx, 5, 0);
    assert!(ctx.client.try_confirm_completion(&ev).is_err());
}

#[test]
fn resale_moves_ownership_and_pays_royalty() {
    let ctx = setup();
    let ev = create(&ctx, 5, 0);
    let bk = ctx.client.book(&ctx.vendor, &ev);

    ctx.client.list_booking(&bk, &120);
    // buyer's cap is below the ask: rejected
    assert!(ctx.client.try_buy_booking(&ctx.buyer, &bk, &119).is_err());

    ctx.client.buy_booking(&ctx.buyer, &bk, &120);
    // royalty = 5% of 120 = 6
    assert_eq!(bal(&ctx, &ctx.buyer), 880);
    assert_eq!(bal(&ctx, &ctx.vendor), 1_014); // 1000 - 100 + 114
    assert_eq!(bal(&ctx, &ctx.organiser), 1_006);
    let b = ctx.client.get_booking(&bk);
    assert_eq!(b.owner, ctx.buyer);
    assert!(!b.listed);

    // the new owner gets the refund when the event is cancelled
    ctx.client.cancel_event(&ev);
    ctx.client.refund(&bk);
    assert_eq!(bal(&ctx, &ctx.buyer), 980);
    assert_eq!(bal(&ctx, &ctx.vendor), 1_014);
}

#[test]
fn resale_cap_delist_and_cutoff() {
    let ctx = setup();
    let ev = create(&ctx, 5, 0);
    let bk = ctx.client.book(&ctx.vendor, &ev);

    // cap is 150% of face value
    assert!(ctx.client.try_list_booking(&bk, &151).is_err());
    ctx.client.list_booking(&bk, &150);

    ctx.client.delist_booking(&bk);
    assert!(ctx.client.try_buy_booking(&ctx.buyer, &bk, &1_000).is_err());

    // no listing or buying once the event has started
    ctx.client.list_booking(&bk, &100);
    set_time(&ctx.env, EVENT_TIME);
    assert!(ctx.client.try_buy_booking(&ctx.buyer, &bk, &1_000).is_err());
    assert!(ctx.client.try_list_booking(&bk, &100).is_err());
}
#[test]
fn organiser_cannot_book_own_event() {
    let ctx = setup();
    let ev = create(&ctx, 5, 0);
    assert!(ctx.client.try_book(&ctx.organiser, &ev).is_err());
}

#[test]
fn organiser_cannot_buy_booking_at_own_event() {
    let ctx = setup();
    let ev = create(&ctx, 5, 0);
    let bk = ctx.client.book(&ctx.vendor, &ev);
    ctx.client.list_booking(&bk, &100);
    assert!(ctx.client.try_buy_booking(&ctx.organiser, &bk, &1_000).is_err());
    // a different buyer is fine
    ctx.client.buy_booking(&ctx.buyer, &bk, &100);
}

#[test]
fn empty_event_earns_no_completion_credit() {
    let ctx = setup();
    let ev = create(&ctx, 5, 0);
    set_time(&ctx.env, EVENT_TIME + 10);
    ctx.client.confirm_completion(&ev);
    assert_eq!(ctx.client.get_stats(&ctx.organiser).completed, 0);
}

#[test]
fn one_booth_per_wallet_per_event() {
    let ctx = setup();
    let ev = create(&ctx, 5, 0);
    ctx.client.book(&ctx.vendor, &ev);
    assert!(ctx.client.try_book(&ctx.vendor, &ev).is_err());
    assert!(ctx.client.has_booth(&ev, &ctx.vendor));
    // a different event is still fine
    let ev2 = create(&ctx, 5, 0);
    ctx.client.book(&ctx.vendor, &ev2);
}

#[test]
fn cannot_buy_a_second_booth_at_same_event() {
    let ctx = setup();
    let ev = create(&ctx, 5, 0);
    let _mine = ctx.client.book(&ctx.buyer, &ev);
    let theirs = ctx.client.book(&ctx.vendor, &ev);
    ctx.client.list_booking(&theirs, &100);
    // the buyer already holds a booth here
    assert!(ctx.client.try_buy_booking(&ctx.buyer, &theirs, &1_000).is_err());
}

#[test]
fn seller_cannot_rebook_after_selling() {
    let ctx = setup();
    let ev = create(&ctx, 5, 0);
    let bk = ctx.client.book(&ctx.vendor, &ev);
    ctx.client.list_booking(&bk, &100);
    ctx.client.buy_booking(&ctx.buyer, &bk, &100);
    assert!(ctx.client.try_book(&ctx.vendor, &ev).is_err());
    assert!(ctx.client.has_booth(&ev, &ctx.buyer));
}
