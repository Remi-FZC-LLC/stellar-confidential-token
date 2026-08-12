#!/usr/bin/env bash
# =============================================================================
# Fund the demo user "Alice" with testnet USDC from the operator treasury, so
# she can deposit into the confidential token. Run this AFTER ./deploy.sh and
# AFTER topping up the operator treasury via the Circle USDC faucet.
#
#   1. Ensure Alice's account exists (friendbot XLM for fees).
#   2. Give Alice a USDC trustline.
#   3. Pay Alice USDC from the operator treasury.
#
# This is the "Alice-only USDC funding on registration" step: the operator
# treasury is the single USDC source, and only the onboarded demo user gets
# funded from it.
# =============================================================================
set -euo pipefail

NETWORK="${NETWORK:-testnet}"
USDC_ISSUER="${USDC_ISSUER:-GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5}"
USDC_ASSET="USDC:${USDC_ISSUER}"

OPERATOR="${OPERATOR:-remi-operator}"
ALICE="${ALICE:-remi-alice}"

# Amount in STROOPS (Stellar classic assets have 7 decimals): 100 USDC default.
ALICE_USDC_STROOPS="${ALICE_USDC_STROOPS:-1000000000}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"

say()  { printf '\n\033[1m==> %s\033[0m\n' "$*"; }
info() { printf '    %s\n' "$*"; }
die()  { printf '\n\033[31mERROR: %s\033[0m\n' "$*" >&2; exit 1; }
soft() { stellar "$@" 2>/dev/null || true; }
last_line() { awk 'NF{l=$0} END{print l}'; }

command -v stellar >/dev/null 2>&1 || die "'stellar' not found on PATH"
stellar keys address "$OPERATOR" >/dev/null 2>&1 || die "operator identity '$OPERATOR' missing — run ./deploy.sh first"
OPERATOR_ADDR="$(stellar keys address "$OPERATOR")"

say "Ensure Alice exists (friendbot)"
if ! stellar keys address "$ALICE" >/dev/null 2>&1; then
  stellar keys generate "$ALICE" --network "$NETWORK" --fund
else
  soft keys fund "$ALICE" --network "$NETWORK"
fi
ALICE_ADDR="$(stellar keys address "$ALICE")"
info "alice addr    = $ALICE_ADDR"
info "operator addr = $OPERATOR_ADDR"

# Pre-check: does the operator treasury actually hold USDC? (SAC balance).
say "Check operator USDC balance"
UNDERLYING="$(stellar contract id asset --asset "$USDC_ASSET" --network "$NETWORK" | last_line)"
BAL="$(stellar contract invoke --id "$UNDERLYING" --source "$OPERATOR" --network "$NETWORK" \
        -- balance --id "$OPERATOR_ADDR" 2>/dev/null | tr -d '"' | last_line || echo 0)"
info "operator USDC = ${BAL:-0} stroops"
if [[ -z "${BAL:-}" || "${BAL:-0}" == "0" ]]; then
  die "operator treasury holds no USDC. Top it up via the Circle faucet first:
       https://faucet.circle.com  →  Stellar Testnet  →  $OPERATOR_ADDR"
fi

say "Give Alice a USDC trustline"
soft tx new change-trust --line "$USDC_ASSET" --source "$ALICE" --network "$NETWORK"

say "Pay Alice USDC from the operator treasury"
stellar tx new payment \
  --destination "$ALICE_ADDR" \
  --asset "$USDC_ASSET" \
  --amount "$ALICE_USDC_STROOPS" \
  --source "$OPERATOR" \
  --network "$NETWORK"

info "funded Alice with $ALICE_USDC_STROOPS stroops USDC ($(awk "BEGIN{print $ALICE_USDC_STROOPS/10000000}") USDC)"
printf '\n\033[1m✅ Alice funded. She can now register + deposit USDC into the confidential token.\033[0m\n'
