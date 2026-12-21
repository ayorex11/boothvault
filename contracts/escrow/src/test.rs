#![cfg(test)]
use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger as _, MockAuth, MockAuthInvoke},
    token, Address, Env, IntoVal,
};

const PRICE: i128 = 100;
const BOND: i128 = 200;
const EVENT_TIME: u64 = 2_000;
const WINDOW: u64 = 500;
const DAY_SECS: u64 = 86_400;
const FULL_BEFORE: u64 = 500; // full refund if cancelled 500s+ before the event
const HALF_BEFORE: u64 = 200; // half refund 200s+ before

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

/// An event on a different date: `offset` seconds after the standard event time.
fn create_on(ctx: &Ctx, offset: u64) -> u32 {
    ctx.client
        .create_event(&ctx.organiser, &PRICE, &5, &(EVENT_TIME + offset), &WINDOW, &0, &FULL_BEFORE, &HALF_BEFORE)
}

/// A brand-new organiser, so a test can hold several events on the same date.
fn other(ctx: &Ctx) -> Address {
    Address::generate(&ctx.env)
}

fn create_by(ctx: &Ctx, who: &Address, capacity: u32) -> u32 {
    ctx.client
        .create_event(who, &PRICE, &capacity, &EVENT_TIME, &WINDOW, &0, &FULL_BEFORE, &HALF_BEFORE)
}

fn create(ctx: &Ctx, capacity: u32, bond: i128) -> u32 {
    ctx.client
        .create_event(&ctx.organiser, &PRICE, &capacity, &EVENT_TIME, &WINDOW, &bond, &FULL_BEFORE, &HALF_BEFORE)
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
    // vendor: fee back (100) plus the whole bond (100) because they were the only booking
    assert_eq!(bal(&ctx, &ctx.vendor), 1_100);
    assert_eq!(ctx.client.get_booking(&bk).status, BookingStatus::Refunded);
    assert_eq!(ctx.client.get_stats(&ctx.organiser).lost_disputes, 1);

    // the whole bond went to the vendor, so there is nothing left to reclaim
    assert!(ctx.client.try_reclaim_bond(&ev).is_err());
    assert_eq!(bal(&ctx, &ctx.organiser), 900);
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

    let ev2 = create_by(&ctx, &other(&ctx), 5);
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
    // a different event on a different date is still fine
    let ev2 = create_on(&ctx, 2 * DAY_SECS);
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

#[test]
fn vendor_cancels_early_for_full_refund_and_booth_reopens() {
    let ctx = setup();
    let ev = create(&ctx, 1, 0);
    let bk = ctx.client.book(&ctx.vendor, &ev); // t=1000, 1000s before the event
    assert!(ctx.client.try_book(&ctx.buyer, &ev).is_err()); // sold out

    ctx.client.cancel_booking(&bk);
    assert_eq!(bal(&ctx, &ctx.vendor), 1_000);
    let b = ctx.client.get_booking(&bk);
    assert_eq!(b.status, BookingStatus::Cancelled);
    assert_eq!(b.refund, PRICE);
    assert_eq!(ctx.client.get_event(&ev).booked, 0);

    // someone else can take the freed booth, but the canceller cannot come back
    ctx.client.book(&ctx.buyer, &ev);
    assert!(ctx.client.try_book(&ctx.vendor, &ev).is_err());
    // cannot cancel twice
    assert!(ctx.client.try_cancel_booking(&bk).is_err());
}

#[test]
fn vendor_cancels_in_middle_tier_for_half_and_organiser_keeps_fee() {
    let ctx = setup();
    let ev = create(&ctx, 5, 0);
    let bk = ctx.client.book(&ctx.vendor, &ev);
    set_time(&ctx.env, 1_600); // 400s before the event: between 200 and 500

    ctx.client.cancel_booking(&bk);
    assert_eq!(bal(&ctx, &ctx.vendor), 950); // 900 + 50
    assert_eq!(bal(&ctx, &ctx.organiser), 1_050); // 1000 + 50 fee
    assert_eq!(ctx.client.get_booking(&bk).refund, 50);
}

#[test]
fn vendor_cannot_cancel_too_late_or_after_start() {
    let ctx = setup();
    let ev = create(&ctx, 5, 0);
    let bk = ctx.client.book(&ctx.vendor, &ev);

    set_time(&ctx.env, 1_900); // only 100s left: inside the no-cancel zone
    assert!(ctx.client.try_cancel_booking(&bk).is_err());
    set_time(&ctx.env, EVENT_TIME);
    assert!(ctx.client.try_cancel_booking(&bk).is_err());
    assert_eq!(ctx.client.get_booking(&bk).status, BookingStatus::Held);
}

#[test]
fn cancelling_booking_shrinks_bond_split_for_the_rest() {
    let ctx = setup();
    let ev = create(&ctx, 5, BOND);
    let first = ctx.client.book(&ctx.vendor, &ev);
    let second = ctx.client.book(&ctx.buyer, &ev);
    ctx.client.cancel_booking(&first);

    ctx.client.cancel_event(&ev);
    ctx.client.refund(&second);
    // the remaining vendor gets their fee back plus the whole bond
    assert_eq!(bal(&ctx, &ctx.buyer), 1_000 + BOND);
}

#[test]
fn vendor_win_pays_bond_share_and_organiser_reclaims_the_rest() {
    let ctx = setup();
    let ev = create(&ctx, 5, BOND); // bond 200, two booths booked => 100 each
    let first = ctx.client.book(&ctx.vendor, &ev);
    let second = ctx.client.book(&ctx.buyer, &ev);

    set_time(&ctx.env, EVENT_TIME + 10);
    ctx.client.confirm_completion(&ev);
    ctx.client.raise_dispute(&first);
    ctx.client.resolve(&first, &false);
    // vendor: 1000 - 100 fee + 100 refund + 100 bond share
    assert_eq!(bal(&ctx, &ctx.vendor), 1_100);

    set_time(&ctx.env, EVENT_TIME + 10 + WINDOW);
    ctx.client.reclaim_bond(&ev);
    ctx.client.release(&second);
    // organiser: 1000 - 200 bond + 100 bond left + 100 payment
    assert_eq!(bal(&ctx, &ctx.organiser), 1_000);
}

#[test]
fn organiser_win_keeps_the_whole_bond() {
    let ctx = setup();
    let ev = create(&ctx, 5, 100);
    let bk = ctx.client.book(&ctx.vendor, &ev);
    set_time(&ctx.env, EVENT_TIME + 10);
    ctx.client.confirm_completion(&ev);
    ctx.client.raise_dispute(&bk);
    ctx.client.resolve(&bk, &true);

    set_time(&ctx.env, EVENT_TIME + 10 + WINDOW);
    ctx.client.reclaim_bond(&ev);
    // 1000 - 100 bond + 100 payout + 100 bond back
    assert_eq!(bal(&ctx, &ctx.organiser), 1_100);
}

#[test]
fn one_booking_per_date_across_events() {
    let ctx = setup();
    let first = create(&ctx, 5, 0);
    let same_date = create_by(&ctx, &other(&ctx), 5);
    let next_week = create_on(&ctx, 7 * DAY_SECS);
    ctx.client.book(&ctx.vendor, &first);
    assert!(ctx.client.try_book(&ctx.vendor, &same_date).is_err());
    assert!(ctx.client.booked_that_day(&ctx.vendor, &EVENT_TIME));
    ctx.client.book(&ctx.vendor, &next_week); // a different date is fine
}

#[test]
fn cancelling_a_booking_or_an_event_frees_the_date() {
    let ctx = setup();
    let first = create(&ctx, 5, 0);
    let second = create_by(&ctx, &other(&ctx), 5);
    let third = create_by(&ctx, &other(&ctx), 5);
    let bk = ctx.client.book(&ctx.vendor, &first);
    ctx.client.cancel_booking(&bk);
    let bk2 = ctx.client.book(&ctx.vendor, &second); // freed by the vendor's own cancellation
    assert!(ctx.client.try_book(&ctx.vendor, &third).is_err());
    ctx.client.cancel_event(&second); // the organiser cancels: the date is free again
    assert!(!ctx.client.booked_that_day(&ctx.vendor, &EVENT_TIME));
    ctx.client.book(&ctx.vendor, &third);
    assert_eq!(ctx.client.get_booking(&bk2).status, BookingStatus::Held);
}

#[test]
fn selling_a_booking_moves_the_date_to_the_buyer() {
    let ctx = setup();
    let first = create(&ctx, 5, 0);
    let other = create_by(&ctx, &other(&ctx), 5);
    let bk = ctx.client.book(&ctx.vendor, &first);
    ctx.client.list_booking(&bk, &100);
    ctx.client.buy_booking(&ctx.buyer, &bk, &100);
    ctx.client.book(&ctx.vendor, &other); // the seller's date is free again
    assert!(ctx.client.try_book(&ctx.buyer, &other).is_err()); // the buyer now holds it
}

#[test]
fn cannot_buy_a_booking_on_a_date_you_already_hold() {
    let ctx = setup();
    let first = create(&ctx, 5, 0);
    let other = create_by(&ctx, &other(&ctx), 5);
    let _mine = ctx.client.book(&ctx.buyer, &first);
    let theirs = ctx.client.book(&ctx.vendor, &other);
    ctx.client.list_booking(&theirs, &100);
    assert!(ctx.client.try_buy_booking(&ctx.buyer, &theirs, &1_000).is_err());
}

#[test]
fn rejects_unbounded_windows_and_far_future_events() {
    let ctx = setup();
    let make = |t: u64, w: u64| {
        ctx.client
            .try_create_event(&ctx.organiser, &PRICE, &5, &t, &w, &0, &FULL_BEFORE, &HALF_BEFORE)
    };
    assert!(make(EVENT_TIME, u64::MAX).is_err()); // would overflow and brick refunds
    assert!(make(EVENT_TIME, 31 * DAY_SECS).is_err());
    assert!(make(1_000 + 366 * DAY_SECS, WINDOW).is_err());
    assert!(make(EVENT_TIME, 30 * DAY_SECS).is_ok());
}

#[test]
fn vendor_win_bond_share_is_capped_at_the_booth_fee() {
    let ctx = setup();
    let ev = create(&ctx, 5, 200); // one booking, so an uncapped share would be the whole 200
    let bk = ctx.client.book(&ctx.vendor, &ev);
    set_time(&ctx.env, EVENT_TIME + 10);
    ctx.client.confirm_completion(&ev);
    ctx.client.raise_dispute(&bk);
    ctx.client.resolve(&bk, &false);
    assert_eq!(bal(&ctx, &ctx.vendor), 1_100); // fee back (100) + capped share (100)

    set_time(&ctx.env, EVENT_TIME + 10 + WINDOW);
    ctx.client.reclaim_bond(&ev);
    assert_eq!(bal(&ctx, &ctx.organiser), 900); // 1000 - 200 + the 100 left over
}

#[test]
fn vendor_can_reclaim_after_the_admin_goes_silent() {
    let ctx = setup();
    let ev = create(&ctx, 5, 0);
    let bk = ctx.client.book(&ctx.vendor, &ev);
    set_time(&ctx.env, EVENT_TIME + 10);
    ctx.client.confirm_completion(&ev);
    ctx.client.raise_dispute(&bk);

    set_time(&ctx.env, EVENT_TIME + 10 + 30 * DAY_SECS - 1);
    assert!(ctx.client.try_claim_stale_dispute(&bk).is_err());
    set_time(&ctx.env, EVENT_TIME + 10 + 30 * DAY_SECS);
    ctx.client.claim_stale_dispute(&bk);
    assert_eq!(bal(&ctx, &ctx.vendor), 1_000);
    assert_eq!(ctx.client.get_booking(&bk).status, BookingStatus::Refunded);
    assert!(ctx.client.try_resolve(&bk, &true).is_err()); // too late for the admin now
}

// ---- the wrong person's signature must be rejected ----
// `mock_auths` replaces the blanket approval used elsewhere: only the named wallet signs.

#[test]
fn only_the_admin_can_resolve_a_dispute() {
    let ctx = setup();
    let ev = create(&ctx, 5, 0);
    let bk = ctx.client.book(&ctx.vendor, &ev);
    set_time(&ctx.env, EVENT_TIME + 10);
    ctx.client.confirm_completion(&ev);
    ctx.client.raise_dispute(&bk);

    // the vendor signs, the admin does not
    ctx.env.mock_auths(&[MockAuth {
        address: &ctx.vendor,
        invoke: &MockAuthInvoke {
            contract: &ctx.client.address,
            fn_name: "resolve",
            args: (bk, false).into_val(&ctx.env),
            sub_invokes: &[],
        },
    }]);
    assert!(ctx.client.try_resolve(&bk, &false).is_err());
    assert_eq!(ctx.client.get_booking(&bk).status, BookingStatus::Disputed);
}

#[test]
fn only_the_vendor_can_claim_a_stale_dispute() {
    let ctx = setup();
    let ev = create(&ctx, 5, 0);
    let bk = ctx.client.book(&ctx.vendor, &ev);
    set_time(&ctx.env, EVENT_TIME + 10);
    ctx.client.confirm_completion(&ev);
    ctx.client.raise_dispute(&bk);
    set_time(&ctx.env, EVENT_TIME + 10 + 30 * DAY_SECS);

    // the organiser signs, not the vendor who owns the booking
    ctx.env.mock_auths(&[MockAuth {
        address: &ctx.organiser,
        invoke: &MockAuthInvoke {
            contract: &ctx.client.address,
            fn_name: "claim_stale_dispute",
            args: (bk,).into_val(&ctx.env),
            sub_invokes: &[],
        },
    }]);
    assert!(ctx.client.try_claim_stale_dispute(&bk).is_err());
}

#[test]
fn only_the_organiser_can_cancel_their_event() {
    let ctx = setup();
    let ev = create(&ctx, 5, 0);
    ctx.env.mock_auths(&[MockAuth {
        address: &ctx.vendor,
        invoke: &MockAuthInvoke {
            contract: &ctx.client.address,
            fn_name: "cancel_event",
            args: (ev,).into_val(&ctx.env),
            sub_invokes: &[],
        },
    }]);
    assert!(ctx.client.try_cancel_event(&ev).is_err());
    assert!(!ctx.client.get_event(&ev).cancelled);
}

#[test]
fn organiser_can_host_only_one_event_per_date() {
    let ctx = setup();
    create(&ctx, 5, 0);
    assert!(ctx.client.hosting_that_day(&ctx.organiser, &EVENT_TIME));
    // the same organiser on the same date is refused
    assert!(ctx
        .client
        .try_create_event(&ctx.organiser, &PRICE, &5, &EVENT_TIME, &WINDOW, &0, &FULL_BEFORE, &HALF_BEFORE)
        .is_err());
    // a different date is fine, and so is a different organiser on the first date
    create_on(&ctx, 2 * DAY_SECS);
    create_by(&ctx, &other(&ctx), 5);
}

#[test]
fn cancelling_an_event_frees_the_organisers_date() {
    let ctx = setup();
    let ev = create(&ctx, 5, 0);
    ctx.client.cancel_event(&ev);
    assert!(!ctx.client.hosting_that_day(&ctx.organiser, &EVENT_TIME));
    create(&ctx, 5, 0); // allowed again
}

#[test]
fn a_refused_event_does_not_use_up_the_date() {
    let ctx = setup();
    // an over-long dispute window is refused...
    assert!(ctx
        .client
        .try_create_event(&ctx.organiser, &PRICE, &5, &EVENT_TIME, &u64::MAX, &0, &FULL_BEFORE, &HALF_BEFORE)
        .is_err());
    // ...and the date is still free afterwards
    assert!(!ctx.client.hosting_that_day(&ctx.organiser, &EVENT_TIME));
    create(&ctx, 5, 0);
}
