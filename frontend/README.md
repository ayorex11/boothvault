# BoothVault frontend

The web app for BoothVault: vendors and organisers book booths, hold money in escrow, resell bookings and settle disputes. It is a Vue 3 single-page app that talks **directly to the Soroban contract** for anything involving money, and to the backend only for descriptions, dispute statements and evidence files.

For what the project does and how to run the whole stack, see the [main README](../README.md). This page covers the frontend on its own.

## Run it

You need Node 20 and the backend running on port 3000 (see the main README).

```bash
npm install
npm run demo      # build, then serve the optimised app on http://localhost:5173
```

| Command | What it does |
|---|---|
| `npm run demo` | Builds and serves the production version. **Use this for testing and demos.** It is much faster than `dev` in a Codespace. |
| `npm run dev` | Development server with hot reload. Convenient while editing, but slow over a Codespace connection. |
| `npm run build` | Builds into `dist/` without serving it. |
| `npm run preview` | Serves an existing `dist/`. |

Both servers forward anything starting with `/api` to the backend on port 3000, so the browser only ever talks to one address. There are no cross-origin settings to configure.

## How it talks to the outside world

- **Reading the contract:** the app simulates read-only contract calls over Soroban RPC. This costs nothing and needs no wallet, so events and listings load for anyone.
- **Writing to the contract:** the app builds the transaction, the wallet signs it, and the app submits it and waits for the result. Private keys never reach the app or the backend.
- **The backend** stores event descriptions and images, dispute statements and evidence files. It never holds money or decides who gets paid.
- **Sign-in** uses a message the wallet signs (SEP-53). The backend checks the signature and returns a seven-day session token. Wallets that cannot sign messages, such as Albedo, are not supported.

Supported wallets: **xBull, Varial (formerly Freighter) and Lobstr**, set to Testnet. The wallet code loads only when you click Connect.

## Configuration

Defaults live in `src/config.js` and point at the deployed contract. To override them without editing code, copy `.env.example` to `.env`:

| Variable | Meaning |
|---|---|
| `VITE_CONTRACT_ID` | Escrow contract address |
| `VITE_TOKEN_ID` | USDC token contract address |
| `VITE_ADMIN_ADDRESS` | The account that can rule on disputes (shows the Admin link) |
| `VITE_RPC_URL` | Soroban RPC endpoint (defaults to the public testnet one) |

After deploying your own contract, run `../scripts/set-addresses.sh <contract> <usdc>` from the repository root. It rewrites these defaults and the main README together. Environment variables are read at build time, so run `npm run demo` again after changing them.

## Screens

| Route | Screen | Who uses it |
|---|---|---|
| `/` | Landing, with the next live event | Everyone |
| `/events`, `/events/:id` | Browse events, event detail and booking | Vendors |
| `/bookings` | My bookings: cancel, resell, claim refunds, release payments | Vendors |
| `/marketplace` | Resold bookings | Vendors |
| `/bookings/:id/dispute` | Raise a dispute with evidence | Vendors |
| `/bookings/:id/dispute/status` | Both sides' accounts, evidence, ruling | Vendor, organiser, admin |
| `/organiser` | Dashboard: events, escrow, trust record, disputes against you | Organisers |
| `/organiser/new` | Create an event (four steps) | Organisers |
| `/admin` | Dispute queue: request more evidence, rule | Administrator only |

## Code layout

```
src/
  config.js        network, contract, token and admin addresses
  chain.js         every contract read and write; the only file that calls the contract
  chainutil.js     amount conversion (7-decimal USDC), argument builders, plain-English errors
  wallet.js        wallet connection and sign-in; the wallet library loads lazily
  api.js           calls to the backend, and file upload/download with the session
  events.js        joins contract data with backend details; trust tiers; cancellation policies
  disputes.js      loads one dispute, keeping only what came from the real parties
  evidence.js      file limits and upload helpers
  actions.js       runs a wallet-signed action with consistent messages
  useNow.js        a ticking clock, so time-based buttons enable themselves
  router.js        routes
  views/           one file per screen
  components/      header, footer, status pill, modal, evidence gallery, stat card, toast
```

## Conventions worth keeping

- **Amounts are integers with 7 decimals** (`10 USDC` is `100000000`). Convert only at the edges, using `chainutil.js`.
- **Trust the contract over the backend.** The app shows a backend record only when it matches the on-chain organiser or booking owner, so someone posting details for an event they do not own is ignored.
- **Errors are written for people.** Contract error codes are mapped to plain sentences in `chainutil.js`. Add a line there when the contract gains a new error.
- **Times are shown in the viewer's local time**, while the "one booking or event per date" rules use West Africa Time (UTC+1), as the contract does.
- **Design tokens** (colours, type scale, spacing) are in `tailwind.config.js`. The visual design started in Google Stitch.

## Troubleshooting

| Problem | Likely cause |
|---|---|
| Events list is empty or errors | The backend is not running on port 3000, or its database is not up |
| "Please pick the same wallet you signed in with" | The wallet extension has a different account selected. Disconnect, pick the account, and connect again |
| Connect works but signing fails | The wallet is on Mainnet. Switch it to Testnet |
| "Your wallet needs test USDC first" | Add the USDC trustline and request funds from the Circle faucet |
| Old addresses show after a redeploy | Run `npm run demo` again, or delete a stale `frontend/.env` |
| The page feels slow | Use `npm run demo`, not `npm run dev` |
