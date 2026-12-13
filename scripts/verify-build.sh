#!/usr/bin/env bash
# Rebuild the contracts from source and check that the wasm hashes match the
# ones deployed on Stellar mainnet.
#
#   scripts/verify-build.sh            # clean build + local checks
#   scripts/verify-build.sh --onchain  # also fetch the deployed wasm from mainnet and compare
#
# Environment:
#   STELLAR   path to stellar-cli 28.1.0 (default: `stellar` on PATH)
#   RPC_URL   mainnet RPC endpoint, required for --onchain (any public Stellar
#             mainnet RPC; the one in deployments/mainnet.json needs an API key).
#             Extra headers can be passed with STELLAR_RPC_HEADERS.
#   KEEP_TARGET=1  skip `rm -rf target` (faster, but not a clean build)
#
# Needs shasum and python3 (on macOS, python3 comes with the Xcode Command
# Line Tools).
#
# The hashes depend on the exact rustc (rust-toolchain.toml: 1.99.1), the exact
# stellar-cli (28.1.0; its version is embedded in the wasm) and the build host.
# They reproduce on macOS arm64. On Linux the verifier and auditor match but the
# token does not (see README, "Reproducibility").
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

STELLAR="${STELLAR:-stellar}"
ONCHAIN=0
for arg in "$@"; do
  case "$arg" in
    --onchain) ONCHAIN=1 ;;
    -h|--help) sed -n '2,21p' "$0"; exit 0 ;;
    *) echo "unknown argument: $arg" >&2; exit 2 ;;
  esac
done

fail() { echo "FAIL  $*" >&2; exit 1; }
ok()   { echo "ok    $*"; }

sha256() { shasum -a 256 "$1" | awk '{print $1}'; }

# --- toolchain ---------------------------------------------------------------
command -v "$STELLAR" >/dev/null 2>&1 || fail "stellar-cli not found (set STELLAR=/path/to/stellar-28.1.0)"
cli_version="$("$STELLAR" --version | head -1 | awk '{print $2}')"
[ "$cli_version" = "28.1.0" ] \
  || fail "need stellar-cli 28.1.0 exactly (its version is in the wasm meta, so in the hash); got $cli_version. Install: cargo install --locked stellar-cli --version 28.1.0"
ok "stellar-cli $("$STELLAR" --version | head -1)"

# rustup picks the toolchain from rust-toolchain.toml in this directory.
rustc_version="$(rustc --version | awk '{print $2}')"
[ "$rustc_version" = "1.99.1" ] \
  || fail "need rustc 1.99.1 (rust-toolchain.toml); got $rustc_version. Install: rustup toolchain install 1.99.1 --target wasm32v1-none"
ok "$(rustc --version)"

host="$(uname -s)/$(uname -m)"
if [ "$host" != "Darwin/arm64" ]; then
  echo "warn  build host is $host; the published hashes were produced on Darwin/arm64." >&2
  echo "warn  On Linux the token wasm is known to differ (README, Reproducibility)." >&2
fi

# --- build -------------------------------------------------------------------
if [ "${KEEP_TARGET:-0}" != "1" ]; then
  rm -rf target
fi
"$STELLAR" contract build

OUT="target/wasm32v1-none/release"

# --- local checks ------------------------------------------------------------
(cd "$OUT" && shasum -a 256 -c "$ROOT/WASM_SHA256SUMS") || fail "wasm hashes differ from WASM_SHA256SUMS"
ok "all wasm match WASM_SHA256SUMS"
(cd vks && shasum -a 256 -c SHA256SUMS >/dev/null) || fail "verification keys differ from vks/SHA256SUMS"
ok "all verification keys match vks/SHA256SUMS"

# --- deployed hashes (deployments/mainnet.json) ------------------------------
read_json() { python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1]));
for k in sys.argv[2].split("."): d=d[k]
print(d)' deployments/mainnet.json "$1"; }

for c in verifier auditor token; do
  built="$(sha256 "$OUT/remura_confidential_$c.wasm")"
  deployed="$(read_json "wasmHashes.$c")"
  [ "$built" = "$deployed" ] || fail "$c: built $built != deployed $deployed"
  ok "$c: built $built == deployed (deployments/mainnet.json)"
done

# --- optional: fetch the live wasm from mainnet ------------------------------
if [ "$ONCHAIN" = "1" ]; then
  rpc="${RPC_URL:-}"
  [ -n "$rpc" ] || fail "--onchain needs RPC_URL=<a Stellar mainnet RPC endpoint>"
  pass="$(read_json networkPassphrase)"
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  for pair in verifier:verifier auditor:auditorRegistry token:token; do
    c="${pair%%:*}"; key="${pair#*:}"
    id="$(read_json "contracts.$key")"
    "$STELLAR" contract fetch --id "$id" --rpc-url "$rpc" --network-passphrase "$pass" \
      --out-file "$tmp/$c.wasm" >/dev/null || fail "could not fetch $c ($id) from $rpc (stellar-cli error above)"
    live="$(sha256 "$tmp/$c.wasm")"
    built="$(sha256 "$OUT/remura_confidential_$c.wasm")"
    [ "$live" = "$built" ] || fail "$c $id: on-chain $live != built $built"
    ok "$c $id: on-chain wasm == built ($live)"
  done
fi

echo "verify-build passed"
