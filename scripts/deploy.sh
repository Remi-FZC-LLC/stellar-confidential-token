#!/usr/bin/env bash
# =============================================================================
# Deploy the Remi confidential-token suite to Stellar TESTNET, wrapping real
# Circle testnet USDC as the underlying asset.
#
#   1. Use a deployer identity (from the user's mnemonic) + friendbot-fund it.
#   2. Derive/ensure the SAC for Circle testnet USDC — the underlying asset.
#   3. Deploy proof-verifier + auditor-registry + (allowlist, blocklist) +
#      the vanilla confidential token (constructor wires them together).
#   4. Register the six UltraHonk verification keys in the verifier.
#   5. Generate a FRESH Grumpkin auditor key and register it at id 0.
#   6. Upload the child wasms and deploy the factory (advanced mode).
#   7. Stand up an operator treasury (USDC trustline) and print the one-time
#      Circle-faucet top-up instructions.
#   8. Write deployments/<network>.json.
#
# DO NOT run this until the deployer mnemonic has been handed off and you have
# reviewed the config below. Deploying spends testnet fees and registers a fresh
# auditor secret (written to a local, gitignored keyfile).
#
# After this script: top up the operator treasury with USDC via the Circle
# faucet (address + amount are printed), then run ./fund-alice.sh.
# =============================================================================
set -euo pipefail

# ----------------------------- configuration ---------------------------------
NETWORK="${NETWORK:-testnet}"
RPC_URL="${RPC_URL:-https://soroban-testnet.stellar.org}"

# Circle's official TESTNET USDC issuer. The underlying is USDC's SAC, NOT XLM.
USDC_ISSUER="${USDC_ISSUER:-GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5}"
USDC_ASSET="USDC:${USDC_ISSUER}"

# stellar CLI identity names.
DEPLOYER="${DEPLOYER:-remi-deployer}"   # admin/manager of verifier+auditor; must exist (from mnemonic)
OPERATOR="${OPERATOR:-remi-operator}"   # treasury that holds USDC and funds demo users

AUDITOR_ID="${AUDITOR_ID:-0}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
WASM_DIR="$ROOT/target/wasm32v1-none/release"
VKS_DIR="$ROOT/circuits/vks"
DEPLOY_DIR="$ROOT/deployments"
KEYFILE="$ROOT/deployments/auditor-key.${NETWORK}.json"   # gitignored (holds the secret)

# ----------------------------- helpers ---------------------------------------
say()  { printf '\n\033[1m==> %s\033[0m\n' "$*"; }
info() { printf '    %s\n' "$*"; }
die()  { printf '\n\033[31mERROR: %s\033[0m\n' "$*" >&2; exit 1; }

# Run stellar and return the last non-empty stdout line (contract id / hash).
last_line() { awk 'NF{l=$0} END{print l}'; }

s() { stellar "$@"; }                       # strict
soft() { stellar "$@" 2>/dev/null || true; } # tolerate failure (idempotent ops)

need() { command -v "$1" >/dev/null 2>&1 || die "'$1' not found on PATH"; }

deploy_contract() { # $1=wasm  $2..=ctor args
  local wasm="$1"; shift
  s contract deploy --wasm "$wasm" --source "$DEPLOYER" --network "$NETWORK" \
     --optimize=false -- "$@" | last_line
}

invoke() { # $1=contract  $2..=method+args
  local id="$1"; shift
  s contract invoke --id "$id" --source "$DEPLOYER" --network "$NETWORK" -- "$@"
}

# ----------------------------- preflight -------------------------------------
need stellar
need node
need xxd

cd "$ROOT"
[[ -d "$WASM_DIR" ]] || die "no wasm found in $WASM_DIR — run ./scripts/build.sh first"
[[ -f "$VKS_DIR/register.vk.bin" ]] || die "no verification keys in $VKS_DIR"

say "Config"
info "network       = $NETWORK"
info "rpc           = $RPC_URL"
info "underlying    = $USDC_ASSET  (Circle testnet USDC)"
info "deployer id   = $DEPLOYER"
info "operator id   = $OPERATOR"

# Deployer identity must already exist (imported from the handed-off mnemonic):
#   stellar keys add $DEPLOYER --seed-phrase   # then paste the 24-word mnemonic
if ! stellar keys address "$DEPLOYER" >/dev/null 2>&1; then
  die "identity '$DEPLOYER' not found. Import the deployer mnemonic first:
       stellar keys add $DEPLOYER --seed-phrase
     (or, for a throwaway test deployer:  stellar keys generate $DEPLOYER --network $NETWORK --fund)"
fi
DEPLOYER_ADDR="$(stellar keys address "$DEPLOYER")"
info "deployer addr = $DEPLOYER_ADDR"

say "Fund deployer via friendbot (idempotent)"
soft keys fund "$DEPLOYER" --network "$NETWORK"

# ----------------------------- 1. underlying USDC SAC ------------------------
say "Ensure the USDC Stellar Asset Contract (SAC) exists"
soft contract asset deploy --asset "$USDC_ASSET" --source "$DEPLOYER" --network "$NETWORK"
UNDERLYING="$(s contract id asset --asset "$USDC_ASSET" --network "$NETWORK" | last_line)"
[[ "$UNDERLYING" == C* ]] || die "could not derive USDC SAC id (got: $UNDERLYING)"
info "USDC SAC      = $UNDERLYING"

# ----------------------------- 2. registries + policies ----------------------
say "Deploy proof-verifier"
VERIFIER="$(deploy_contract "$WASM_DIR/remi_proof_verifier.wasm" \
  --admin "$DEPLOYER_ADDR" --manager "$DEPLOYER_ADDR")"
info "verifier      = $VERIFIER"

say "Deploy auditor-registry"
AUDITOR="$(deploy_contract "$WASM_DIR/remi_auditor_registry.wasm" \
  --admin "$DEPLOYER_ADDR" --manager "$DEPLOYER_ADDR")"
info "auditor       = $AUDITOR"

say "Deploy allowlist + blocklist policies (owner = deployer)"
ALLOWLIST="$(deploy_contract "$WASM_DIR/remi_allowlist_policy.wasm" --owner "$DEPLOYER_ADDR")"
BLOCKLIST="$(deploy_contract "$WASM_DIR/remi_blocklist_policy.wasm" --owner "$DEPLOYER_ADDR")"
info "allowlist     = $ALLOWLIST"
info "blocklist     = $BLOCKLIST"

# ----------------------------- 3. the token ----------------------------------
say "Deploy the vanilla confidential token (underlying = USDC SAC)"
TOKEN="$(deploy_contract "$WASM_DIR/remi_confidential_token.wasm" \
  --underlying_asset "$UNDERLYING" --verifier "$VERIFIER" --auditor "$AUDITOR")"
info "token         = $TOKEN"

# ----------------------------- 4. verification keys --------------------------
say "Register the six UltraHonk verification keys (keccak transcript)"
# CircuitType discriminants: Register=0 Withdraw=1 Transfer=2 SpenderTransfer=3
# SetSpender=4 RevokeSpender=5.
register_vk() { # $1=name  $2=circuit_type
  local hex; hex="$(xxd -p "$VKS_DIR/$1.vk.bin" | tr -d '\n')"
  invoke "$VERIFIER" register_verification_key \
    --circuit_type "$2" --vk "$hex" --operator "$DEPLOYER_ADDR" >/dev/null
  info "registered VK $1 (circuit $2)"
}
register_vk register          0
register_vk withdraw          1
register_vk transfer          2
register_vk spender_transfer  3
register_vk set_spender       4
register_vk revoke_spender    5

# ----------------------------- 5. auditor key --------------------------------
say "Generate a fresh Grumpkin auditor key and register it (id $AUDITOR_ID)"
mkdir -p "$DEPLOY_DIR"
AUD_PUB="$(node "$ROOT/scripts/gen-auditor-key.mjs" --out "$KEYFILE")"
[[ ${#AUD_PUB} -eq 128 ]] || die "auditor pubkey is not 128 hex chars: $AUD_PUB"
invoke "$AUDITOR" register_key \
  --auditor_id "$AUDITOR_ID" --point "$AUD_PUB" --operator "$DEPLOYER_ADDR" >/dev/null
info "auditor pubkey= $AUD_PUB"
info "auditor secret= (written to $KEYFILE — gitignored, keep offline)"

# ----------------------------- 6. factory (advanced mode) --------------------
say "Upload child wasms + deploy factory"
upload() { s contract upload --wasm "$1" --source "$DEPLOYER" --network "$NETWORK" | last_line; }
VANILLA_HASH="$(upload "$WASM_DIR/remi_confidential_token.wasm")"
COMPLIANT_HASH="$(upload "$WASM_DIR/remi_compliant_token.wasm")"
ALLOWLIST_HASH="$(upload "$WASM_DIR/remi_allowlist_policy.wasm")"
BLOCKLIST_HASH="$(upload "$WASM_DIR/remi_blocklist_policy.wasm")"
FACTORY="$(deploy_contract "$WASM_DIR/remi_token_factory.wasm" \
  --vanilla_token_wasm "$VANILLA_HASH" \
  --compliant_token_wasm "$COMPLIANT_HASH" \
  --allowlist_wasm "$ALLOWLIST_HASH" \
  --blocklist_wasm "$BLOCKLIST_HASH")"
info "factory       = $FACTORY"

# ----------------------------- 7. operator treasury --------------------------
say "Stand up the operator treasury"
if ! stellar keys address "$OPERATOR" >/dev/null 2>&1; then
  info "creating + friendbot-funding operator identity '$OPERATOR'"
  s keys generate "$OPERATOR" --network "$NETWORK" --fund
else
  soft keys fund "$OPERATOR" --network "$NETWORK"
fi
OPERATOR_ADDR="$(stellar keys address "$OPERATOR")"
info "operator addr = $OPERATOR_ADDR"
info "establishing operator USDC trustline"
soft tx new change-trust --line "$USDC_ASSET" --source "$OPERATOR" --network "$NETWORK"

# ----------------------------- 8. write deployment ---------------------------
say "Write deployment record"
OUT="$DEPLOY_DIR/${NETWORK}.json"
cat > "$OUT" <<JSON
{
  "network": "$NETWORK",
  "rpcUrl": "$RPC_URL",
  "underlyingAsset": "$USDC_ASSET",
  "usdcIssuer": "$USDC_ISSUER",
  "deployer": "$DEPLOYER_ADDR",
  "operatorTreasury": "$OPERATOR_ADDR",
  "contracts": {
    "token": "$TOKEN",
    "verifier": "$VERIFIER",
    "auditor": "$AUDITOR",
    "underlying": "$UNDERLYING",
    "allowlist": "$ALLOWLIST",
    "blocklist": "$BLOCKLIST",
    "factory": "$FACTORY"
  },
  "wasmHashes": {
    "vanillaToken": "$VANILLA_HASH",
    "compliantToken": "$COMPLIANT_HASH",
    "allowlist": "$ALLOWLIST_HASH",
    "blocklist": "$BLOCKLIST_HASH"
  },
  "auditor": {
    "id": $AUDITOR_ID,
    "publicKeyHex": "$AUD_PUB"
  }
}
JSON
info "wrote $OUT"

# ----------------------------- next steps ------------------------------------
cat <<NEXT

$(printf '\033[1m✅ Suite deployed to %s.\033[0m' "$NETWORK")

NEXT STEP — one-time Circle USDC faucet top-up (MANUAL, user action):
  Send testnet USDC to the operator treasury so it can fund demo users:

      operator address : $OPERATOR_ADDR
      asset            : $USDC_ASSET
      suggested amount : 1000 USDC   (enough for many demo runs)

  Circle testnet USDC faucet: https://faucet.circle.com  (select "Stellar Testnet")

THEN fund the demo user Alice:
      ./scripts/fund-alice.sh          # gives Alice a USDC trustline + starting balance

The auditor SECRET is in: $KEYFILE  (gitignored). Keep it offline; it is what
the auditor/console uses to decrypt transfer ciphertexts.
NEXT
