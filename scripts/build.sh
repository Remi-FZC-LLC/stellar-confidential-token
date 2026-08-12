#!/usr/bin/env bash
# Build every contract in the workspace to wasm and report artifact sizes
# against the 128 KB per-contract network limit.
#
# MUST use `stellar contract build` (not plain `cargo build`): stellar-tokens
# transitively enables soroban-sdk's `experimental_spec_shaking_v2` feature,
# which only the stellar-cli build path handles. The rust-toolchain.toml pin
# selects Rust stable + the wasm32v1-none target automatically.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

TARGET="wasm32v1-none"
LIMIT=131072  # 128 KiB

echo "==> stellar contract build (target $TARGET)"
stellar contract build

OUT="$ROOT/target/$TARGET/release"
echo
echo "==> Built wasm artifacts (limit ${LIMIT} bytes):"
status=0
for w in \
  remi_confidential_token \
  remi_compliant_token \
  remi_proof_verifier \
  remi_auditor_registry \
  remi_token_factory \
  remi_allowlist_policy \
  remi_blocklist_policy
do
  f="$OUT/$w.wasm"
  if [[ -f "$f" ]]; then
    size=$(wc -c < "$f")
    flag="ok"
    if (( size > LIMIT )); then flag="OVER LIMIT"; status=1; fi
    printf '    %-28s %8d bytes  [%s]\n' "$w.wasm" "$size" "$flag"
  else
    printf '    %-28s %s\n' "$w.wasm" "MISSING"; status=1
  fi
done

exit $status
