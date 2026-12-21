# BoothVault: notes for contributors and coding agents

Escrow for event vendors on Stellar. The Soroban contract is the source of truth for money; the backend and frontend never decide who gets paid.

## Layout

- `contracts/escrow/src/lib.rs` – contract (`#![no_std]`). `test.rs` – host-side tests.
- `backend/` – Axum + sqlx + PostgreSQL. `schema.sql` is applied at startup.
- `frontend/` – Vue 3 + Vite + Tailwind. `src/chain.js` is the only place that talks to the contract.
- `scripts/set-addresses.sh` – writes deployed contract and USDC addresses into the frontend config and the README.

## Commands

```sh
cargo test                       # contract tests (workspace root)
stellar contract build           # builds target/wasm32v1-none/release/escrow.wasm
docker compose up -d db          # PostgreSQL
cd backend && cargo run          # API on :3000
cd frontend && npm run demo      # build and serve on :5173 (proxies /api to :3000)
```

Use `stellar contract build`, not a plain `cargo build --target ...`.

## Rules worth keeping

- Any contract change means a new deployment and a new contract address. Run `scripts/set-addresses.sh` and reset the database tables.
- Amounts are 7-decimal integers (`10 USDC = 100000000`). Convert only at the edges (`frontend/src/chainutil.js`).
- Every mutating contract call needs `require_auth` from the right party, and a test that a wrong signer is rejected.
- The frontend trusts a backend record only if it matches the on-chain owner or organiser.
