#!/usr/bin/env bash
# Usage: scripts/set-addresses.sh <escrow-contract-id> <usdc-token-contract-id>
# Writes the deployed addresses into the frontend defaults and the README table.
set -euo pipefail

if [ $# -ne 2 ]; then
  echo "Usage: $0 <escrow-contract-id> <usdc-token-contract-id>"
  exit 1
fi
CONTRACT="$1"
TOKEN="$2"
for v in "$CONTRACT" "$TOKEN"; do
  if ! [[ "$v" =~ ^C[A-Z0-9]{55}$ ]]; then
    echo "That does not look like a contract address (56 characters starting with C): $v"
    exit 1
  fi
done

cd "$(dirname "$0")/.."
sed -i -E "s/(VITE_CONTRACT_ID \|\| ')[A-Z0-9]+'/\1${CONTRACT}'/" frontend/src/config.js
sed -i -E "s/(VITE_TOKEN_ID \|\| ')[A-Z0-9]+'/\1${TOKEN}'/" frontend/src/config.js
sed -i -E "s#<!-- CONTRACT_ID -->.*<!-- /CONTRACT_ID -->#<!-- CONTRACT_ID -->\`${CONTRACT}\`<!-- /CONTRACT_ID -->#" README.md
sed -i -E "s#<!-- USDC_ID -->.*<!-- /USDC_ID -->#<!-- USDC_ID -->\`${TOKEN}\`<!-- /USDC_ID -->#" README.md
# an old override in frontend/.env would hide the new default
[ -f frontend/.env ] && sed -i '/^VITE_CONTRACT_ID=/d;/^VITE_TOKEN_ID=/d' frontend/.env || true

echo "Updated frontend/src/config.js and README.md:"
echo "  escrow contract: $CONTRACT"
echo "  USDC token:      $TOKEN"
