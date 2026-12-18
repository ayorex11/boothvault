# BoothVault frontend

Vue 3 + Vite + Tailwind, ported from the Stitch designs. The design tokens
(colours, type scale, spacing, radii) live in `tailwind.config.js` exactly as
Stitch exported them.

## Run

    npm install
    npm run dev        # http://localhost:5173

Open `/screens` for an index of every screen.

## Status

Every screen is a static port of the Stitch design in `src/views/`. Next we wire
each one to live data (wallet, Soroban contract, backend).
