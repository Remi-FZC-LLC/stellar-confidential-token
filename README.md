# Remi Confidential Token (Stellar / Soroban)

Remi's own confidential-token contract suite for Stellar — deliverable **1.1**
of the Remi grant. Balances are Pedersen commitments on the Grumpkin curve, and
every state transition is proven with an UltraHonk zero-knowledge proof verified
**on-chain**. A designated auditor can decrypt transfer amounts off-chain via a
registered Grumpkin key.

These contracts are thin, deployable wrappers. We do **not** reimplement any
cryptography — we build directly on the upstream MIT libraries and own the
repository, the wrapper code, the naming, the configuration, and the deployment:

- **OpenZeppelin `stellar-contracts`** — the confidential-token implementation,
  the verifier/auditor registry traits, the access-control + compliance
  machinery, and the allowlist/blocklist primitives. Pinned to branch
  `feat/confidential-verifier-ultrahonk`, commit `539968f`.
- **Nethermind `rs-soroban-ultrahonk`** — the on-chain UltraHonk proof verifier
  backend (pinned transitively to commit `661db07`).

> ⚠️ **Not production ready.** The UltraHonk verifier backend and the circuits
> behind the verification keys are unaudited. Testnet only; do not use with real
> value.

## The suite

| Crate (`contracts/…`) | wasm | Role |
|---|---|---|
| `confidential-token` | `remi_confidential_token.wasm` | Vanilla confidential token (`NoHooks`) — the deployed token. `register` / `deposit` / `merge` / `withdraw` / `confidential_transfer`. |
| `compliant-token` | `remi_compliant_token.wasm` | Same token with `ComplianceHooks` — owner freeze/unfreeze + optional policy + optional SAC passthrough. |
| `proof-verifier` | `remi_proof_verifier.wasm` | UltraHonk verification-key registry; `verify_proof` runs the Nethermind backend. Manager-gated key management. |
| `auditor-registry` | `remi_auditor_registry.wasm` | Grumpkin auditor public-key registry, indexed by `auditor_id`. Manager-gated. |
| `token-factory` | `remi_token_factory.wasm` | Deploys token/policy instances from installed wasm hashes (advanced mode). |
| `policies/allowlist` | `remi_allowlist_policy.wasm` | Ownable allowlist policy (`is_authorized`). |
| `policies/blocklist` | `remi_blocklist_policy.wasm` | Ownable blocklist policy (`is_authorized`). |

The three contracts required for a working instance are **token + proof-verifier
+ auditor-registry**; the constructor of the token binds the other two plus the
underlying asset. The compliant token, policies, and factory extend the suite.

### Underlying asset: Circle testnet USDC

The token's underlying SEP-41 asset is the **Stellar Asset Contract (SAC) for
Circle's testnet USDC** (issuer `GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5`),
not native XLM. The underlying must have exact-transfer semantics (no
fee-on-transfer, no rebasing) — USDC qualifies.

## Layout

```
Cargo.toml                workspace (pins OZ @ 539968f, Nethermind @ 661db07)
rust-toolchain.toml       Rust stable + wasm32v1-none
contracts/                the seven wrapper crates (table above)
circuits/                 prebuilt MIT circuit artifacts + pinned VKs (see ATTRIBUTION.md)
  register.json transfer.json withdraw.json
  vks/*.vk.bin            on-chain verification keys, one per CircuitType
  disclosure/             off-chain selective-disclosure artifacts
scripts/                  build.sh, deploy.sh, fund-alice.sh, gen-auditor-key.mjs, README.md (runbook)
deployments/              generated <network>.json + gitignored auditor secret
LICENSE NOTICE THIRD-PARTY-LICENSES.md
```

## Build

```bash
./scripts/build.sh          # == stellar contract build + size report
```

`stellar contract build` is **required** (not plain `cargo build`):
`stellar-tokens` transitively enables soroban-sdk's `experimental_spec_shaking_v2`
feature, which only the stellar-cli build path handles. Output goes to
`target/wasm32v1-none/release/*.wasm`; every artifact must be ≤ 128 KB.

## Mandatory: keccak transcript

The on-chain UltraHonk verifier uses a **keccak256 Fiat–Shamir transcript**. The
vendored verification keys were generated with a keccak transcript, and every
proof submitted on-chain must be too, or verification fails. See
`circuits/ATTRIBUTION.md`.

## Deploy

See [`scripts/README.md`](scripts/README.md) for the full ordered runbook. In
short: build → import the deployer mnemonic → `./scripts/deploy.sh` → top up the
operator treasury from the Circle USDC faucet → `./scripts/fund-alice.sh`.

The proving side of `register` / `withdraw` / `confidential_transfer` (witness
building + UltraHonk proof generation, keccak transcript) is performed
client-side by the Remi console / SDK, not by these scripts.

## License

MIT — © 2026 PravicaInc (Remi). Builds on OpenZeppelin `stellar-contracts`
(© 2024 OpenZeppelin, MIT) and Nethermind `rs-soroban-ultrahonk`
(© 2025 Changmin Cho, MIT). Full notices in [`NOTICE`](NOTICE) and
[`THIRD-PARTY-LICENSES.md`](THIRD-PARTY-LICENSES.md).
