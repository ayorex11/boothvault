# BoothVault

**Programmable escrow for event vendors and organisers, built on Stellar (Soroban) with USDC.**

Vendors at pop-up markets and bazaars usually pay booth fees up front and hope the event happens. BoothVault holds that money in a smart contract instead of in the organiser's pocket. It is released to the organiser only after the event is confirmed and nobody has disputed it, and it goes back to the vendor if the event is cancelled, never confirmed, or a dispute is decided in their favour. Organisers stake a bond so a vendor's trust in them is backed by money, not words.

> Testnet only. This is a hackathon project (Stellar Hacks: Full Orbit), not audited, and it should not hold real funds.

## Deployed on Stellar testnet

| | |
|---|---|
| Escrow contract | <!-- CONTRACT_ID -->`CCF7C6Z55YOE5VLXM7KC3XAQIDMARUNLV3NHRXA42YMVYZWNKUS5SAQB`<!-- /CONTRACT_ID --> |
| USDC token contract (Circle testnet USDC) | <!-- USDC_ID -->`CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA`<!-- /USDC_ID --> |
| USDC issuer | `GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5` |

Look any address up on [stellar.expert](https://stellar.expert/explorer/testnet). Every deposit, release and refund in the app links to its transaction there.

## What makes it different

Plain escrow is a known idea. BoothVault adds three things that make it fit the real problem:

1. **Organiser bonds.** An organiser stakes USDC when creating an event. If they cancel after vendors have booked, or never confirm the event, the bond is shared with the vendors on top of their refunds. A new organiser can buy trust by staking more.
2. **An on-chain trust record.** The contract counts each organiser's completed events, cancellations and disputes lost. The app shows it as a badge (New, Trusted, Verified, Mixed record).
3. **Tradeable booth reservations.** A vendor who cannot attend can resell a booking on a marketplace. The escrowed money stays put and only ownership moves. The price is capped at 150% of face value and the organiser earns a 5% royalty on every resale.

## Screenshots

All of these were captured from a real run on Stellar testnet with Circle USDC. Nothing is mocked. Every action below is a signed transaction, and the explorer pages at the end show the contract calls.

![The landing page, with no events yet](docs/screenshots/landing.jpg)

### The core flow

| | |
|---|---|
| ![Event page with the escrow protections spelled out](docs/screenshots/event-escrow.jpg) | ![Listing a booking for resale](docs/screenshots/resale-list.jpg) |
| **Booking.** The booth fee is held in escrow, and the page spells out the refund, bond and dispute rules before the vendor pays. | **Listing for resale.** The price is capped at 150% of face value, and 5% goes to the organiser as a royalty. |
| ![Buying a resold booking](docs/screenshots/resale-buy.jpg) | ![An organiser's trust record after a clean event](docs/screenshots/trust-record.jpg) |
| **Buying it.** The money already in escrow stays put and only ownership moves. The buyer sees exactly who gets what. | **Trust record.** A clean event moves the organiser to "Trusted". The record is read from the contract, not a database. |

### Disputes: both sides are heard

| | |
|---|---|
| ![Raising a dispute with a photo attached](docs/screenshots/dispute-evidence.jpg) | ![The organiser is told about the dispute](docs/screenshots/organiser-banner.jpg) |
| **Raising a dispute.** The vendor describes the problem and attaches photos, video or a PDF. The funds lock. | **The organiser is told.** A banner on their dashboard says a dispute needs a response, with a button to answer. |
| ![The vendor's account next to the organiser's response](docs/screenshots/both-sides.jpg) | ![The administrator's queue](docs/screenshots/admin-queue.jpg) |
| **Both sides.** The vendor's account and the organiser's response, each with its own evidence, side by side. | **The administrator** sees both sides, can request more evidence, then pays the organiser or refunds the vendor. |

![The vendor sees the ruling and the administrator's message](docs/screenshots/ruling.jpg)

**The ruling.** Both parties see the decision and the administrator's reasoning, and it is recorded on Stellar.

### The safety nets

| | |
|---|---|
| ![A vendor claims a refund because the organiser never confirmed](docs/screenshots/claim-refund.jpg) | ![The organiser releases payments and reclaims the bond](docs/screenshots/release-and-bond.jpg) |
| **The organiser never confirmed.** The event is over, nobody confirmed it, and the vendor can take the fee back. | **The clean path.** After the dispute window, payments release to the organiser and the bond comes back. |

### On-chain proof

Each page below is the Stellar Expert record of one real transaction, showing the contract function that was called. You can browse every transaction the contract has handled in the [contract's activity page](https://stellar.expert/explorer/testnet/contract/CCF7C6Z55YOE5VLXM7KC3XAQIDMARUNLV3NHRXA42YMVYZWNKUS5SAQB).

| | |
|---|---|
| ![Transaction calling create_event](docs/screenshots/tx-create-event.jpg) | ![Transaction calling book](docs/screenshots/tx-book.jpg) |
| `create_event`: the organiser creates an event and stakes the bond. | `book`: the vendor's USDC moves into the contract. |
| ![Transaction calling confirm_completion](docs/screenshots/tx-confirm.jpg) | ![Transaction calling release](docs/screenshots/tx-release.jpg) |
| `confirm_completion`: the organiser confirms, and the dispute window opens. | `release`: payment goes to the organiser after the window. |
| ![Transaction calling resolve](docs/screenshots/tx-resolve.jpg) | ![Transaction calling reclaim_bond](docs/screenshots/tx-reclaim-bond.jpg) |
| `resolve`: the administrator rules on a dispute. | `reclaim_bond`: the organiser gets their bond back. |

## How it works

1. An organiser creates an event: price, number of booths, date, dispute window, a vendor cancellation policy, and a bond.
2. A vendor books a booth and the price moves into the contract.
3. A vendor can cancel before the event (full, half, or no refund depending on the organiser's policy), or list the booking for resale.
4. After the event starts, the organiser confirms it happened. This opens the dispute window.
5. If nobody disputes, anyone can release the payment to the organiser once the window ends, and the organiser reclaims their bond.
6. If a vendor disputes, the money stays locked. Both sides can add statements and evidence (photos, short video, PDF). The administrator can ask for more evidence, then rules for one side. If the administrator never rules, the vendor can take their fee back after 30 days.
7. If the organiser cancels, or never confirms in time, every vendor can claim a refund plus an equal share of the bond.

## Rules the contract enforces

| Rule | Why |
|---|---|
| Organisers cannot book or buy booths at their own events | Stops self-dealing to farm trust |
| An event nobody booked earns no completion credit | Stops empty "completed" events |
| One booth per wallet per event, even after selling | Stops hoarding and flipping |
| One live booking per wallet per date (West Africa Time) | Stops double-booking |
| One event per organiser per date | Stops fake busyness and double-booked organisers |
| Dispute window at most 30 days, events at most 1 year ahead | An organiser cannot lock vendor money indefinitely |
| Resale at most 150% of face value, 5% royalty to the organiser | Limits scalping |
| On a vendor win, the vendor also gets a share of the bond, capped at one booth fee | Penalty proportionate to the harm |
| Admin silent for 30 days, vendor reclaims the fee | Disputes cannot stay locked forever |
| Every action is signed by the right person, checked by tests | Wrong signer is rejected |

## Repository layout

```
contracts/escrow   Soroban smart contract (Rust) and its tests
backend            Axum + PostgreSQL: sign-in, event details, dispute statements, evidence files
frontend           Vue 3 + Vite + Tailwind app (talks to the chain and the backend)
scripts            helper to write deployed addresses into the app and this README
docker-compose.yml PostgreSQL for local development
```

The **contract is the source of truth for money and status.** The backend only stores what a blockchain is bad at: titles, descriptions, images, dispute text and evidence files. It never holds or moves funds, and the app trusts a stored record only when it matches what the contract says.

## Run it

You need: Rust (with the `wasm32v1-none` target), the [Stellar CLI](https://developers.stellar.org/docs/tools/cli), Node 20, Docker, and a Stellar wallet browser extension set to **Testnet** (xBull, Varial or Lobstr; Albedo cannot sign the login message).

```bash
# 1. database
docker compose up -d db

# 2. backend (terminal 1)
cd backend
cp .env.example .env
cargo run                 # listens on :3000

# 3. frontend (terminal 2)
cd frontend
npm install
npm run demo              # builds and serves on :5173
```

Open http://localhost:5173 (or the forwarded port in Codespaces), click **Connect wallet**, and sign in.

### Get test money

1. **XLM for fees:** `curl "https://friendbot.stellar.org/?addr=YOUR_ADDRESS"`
2. **Add a USDC trustline** in your wallet: asset `USDC`, issuer `GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5`.
3. **Get USDC** from [faucet.circle.com](https://faucet.circle.com) (choose Stellar testnet).

### Try the admin screen

Ruling on disputes needs the **administrator account** that was set when the contract was deployed, and its key is not in this repository. To try that part yourself, deploy your own copy:

```bash
cargo test
stellar contract build
stellar keys generate admin --network testnet --fund
USDC=$(stellar contract id asset --asset USDC:GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5 --network testnet)
CONTRACT=$(stellar contract deploy --wasm target/wasm32v1-none/release/escrow.wasm \
  --source-account admin --network testnet -- --admin $(stellar keys address admin) --token $USDC | tail -n 1)
./scripts/set-addresses.sh $CONTRACT $USDC
```

Then set `ADMIN_ADDRESS` in `backend/.env` and `VITE_ADMIN_ADDRESS` in `frontend/.env` to your admin's address, and import the admin key into a wallet.

## A five-minute walkthrough

Use short timings so everything can be seen live. In the app, create an event with the vendor cancellation policy **Demo** and a dispute window of **2 minutes (demo)**.

1. As the organiser, create an event starting about 10 minutes away with a small bond.
2. As a vendor (a second wallet), book it. Watch the price move into escrow.
3. List the booking for resale, and buy it from a third wallet on the Marketplace.
4. At the start time, the organiser confirms completion on the dashboard.
5. The new owner raises a dispute with a photo. The organiser sees a banner and responds with their side.
6. The administrator requests more evidence, then rules for the vendor. Check the bond share and the trust record.
7. In a second event, let the window pass undisputed and watch the payment release and the bond come back.

## Tests

```bash
cargo test        # 36 contract tests
```

They cover the money paths (release, refunds, bond shares, resale, cancellation tiers), the integrity rules above, and that the wrong signer is rejected.

## Design decisions

- **The contract holds the truth.** If the database were wiped, no money or status would be lost. Only descriptions and evidence would.
- **Pull, not push.** Each release or refund is one booking per call, so there is no loop over an unbounded list.
- **Evidence is private and fingerprinted.** Files need a sign-in and are visible only to the vendor, the organiser and the administrator. Each file gets a SHA-256 fingerprint so a swapped file is detectable.
- **The organiser confirms the event, and the vendor can contest it.** The confirmation deadline is the same length as the dispute window, so with a 2-minute demo window the organiser has 2 minutes after the start to confirm. Real events should use 24 to 72 hours.


## Who it's for, and what comes next

BoothVault is for the people who run and sell at small recurring events: pop-up markets, bazaars, craft fairs and trade stalls. Vendors typically pay a booth fee weeks ahead, by bank transfer, to an organiser they may not know. If the event is cancelled or goes wrong, getting that money back depends on goodwill. BoothVault gives vendors a guarantee and gives honest organisers a way to prove they are reliable, through a staked bond and a public track record.

**How it could sustain itself (not built; the contract is deliberately fee-free for now):**

- A small fee, for example 1 to 2%, taken only when a payment is released to the organiser after a successful event, so the platform earns only when both sides are satisfied.
- A share of the resale royalty on resold bookings.
- Paid tools for operators who run many events: recurring-event templates, vendor lists and reports.
- Optional identity-verified organiser badges, which would also address the one-wallet-per-person limit described below.

**Next technical steps:** an indexer so listings scale beyond demo size, mainnet deployment after an audit, and local on- and off-ramps so vendors can pay and withdraw in local currency.

## Known limitations

Honest about what a hackathon build does not do:

- **One wallet is not one person.** The one-booth, one-date and one-event rules and the trust badge are per wallet. Someone with several wallets can get around them. Fixing that needs identity checks.
- **A single administrator** rules on disputes, with no rotation or multisig. The 30-day backstop limits the damage of an absent administrator, but a dispute raised in bad faith also wins by default if the administrator never acts.
- **The backend does not read the blockchain.** Who may see a dispute's files is decided from saved records, so it stops casual snooping, not a determined impostor. The production fix is for the backend to verify against the contract.
- **Evidence uploads** accept only photo, video and PDF types by their declared type, up to 25 MB, stored in the database. There are no file-content scans or rate limits.
- **Scale.** The app reads bookings one at a time from the contract. An indexer built on the contract's events is the next step.
- **Resale caveat.** A buyer who pays a premium is still refunded at the original price (plus a bond share) if the event fails.
- **Dates use West Africa Time (UTC+1)** for the per-date rules.
- The sign-in token is kept in the browser's local storage.

## Built with

Soroban SDK 30 (Rust), Stellar testnet and Circle USDC, Axum 0.8 and PostgreSQL 16 (sqlx), Vue 3, Vite, Tailwind CSS, `@stellar/stellar-sdk`, and Stellar Wallets Kit.
