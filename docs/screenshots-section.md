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
