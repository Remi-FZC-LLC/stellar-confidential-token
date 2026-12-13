# Remura confidential USDC contracts (Stellar mainnet)

These are the Soroban contracts behind Remura's confidential USDC on Stellar
mainnet, deployed on 11 December 2026 at ledger 65934585. They run a gated,
small-amount pilot. The repository holds the exact source and toolchain pins,
so anyone can rebuild the wasm and check that it matches what is on chain.

Balances are Pedersen commitments on the Grumpkin curve. Each operation that
spends private state carries an UltraHonk proof, which the verifier contract
checks on chain. A registered auditor key can decrypt transfer amounts off
chain. The underlying asset is Circle's USDC on Stellar.

The contracts are **OpenZeppelin stellar-contracts v0.8.0 confidential example
contracts, byte for byte**. Remura wrote no contract code. See
[Security status](#security-status) before you rely on them.

> The August 2026 grant suite (`remi_*` crates, OpenZeppelin feature branch
> `539968f`, testnet only) that used to live here is at tag
> [`grant-2026-08`](https://github.com/Remi-FZC-LLC/stellar-confidential-token/tree/grant-2026-08).

## Deployed contracts (mainnet)

| Contract | Contract id | Wasm sha256 |
|---|---|---|
| Verifier (UltraHonk VK registry + `verify_proof`) | [`CARRN6VURPPLNO2PGHERBD5IMGSBJT4DGECFKBJP7TWOCPOP4SJVIKXF`](https://stellar.expert/explorer/public/contract/CARRN6VURPPLNO2PGHERBD5IMGSBJT4DGECFKBJP7TWOCPOP4SJVIKXF) | `f6ca9bcf48d84f421bb487f0b521e3b091c608a1077662423ec951eff239f628` |
| Auditor registry (Grumpkin auditor keys) | [`CCS2242HA3OB5F7NBYGEHK63YQWKLKCUOXHFRZ4DKPPD6VUIRQ46RJOC`](https://stellar.expert/explorer/public/contract/CCS2242HA3OB5F7NBYGEHK63YQWKLKCUOXHFRZ4DKPPD6VUIRQ46RJOC) | `b8b247677b7d8148a4f82fabebf787eb0a43f995373adb6cc6e9d3564952c137` |
| Confidential token (compliant token) | [`CBMEYDHUGZRLMDI5H6URYGZ2XNBBQDQG7C6Z3JXYRMTADX6F24RXVDW4`](https://stellar.expert/explorer/public/contract/CBMEYDHUGZRLMDI5H6URYGZ2XNBBQDQG7C6Z3JXYRMTADX6F24RXVDW4) | `c8464491d0a9e1d3f0b26ec2d1a7d1fa8aae4601cacad8b732c935711a136cd3` |

- Underlying asset: USDC, issuer `GA5ZSEJYB37JRC5AVCIA5MOP4RHTM335X2KGX3IHOJAPP5RE34K4KZVN`,
  Stellar Asset Contract [`CCW67TSZV3SSS2HXMBQ5JFGCKJNXKZM7UQUWUZPUTHXSTZLEO7SJMI75`](https://stellar.expert/explorer/public/contract/CCW67TSZV3SSS2HXMBQ5JFGCKJNXKZM7UQUWUZPUTHXSTZLEO7SJMI75).
- Network passphrase: `Public Global Stellar Network ; September 2015`.
- The full public deployment record is [`deployments/mainnet.json`](deployments/mainnet.json),
  and the output of the post-deploy check run against mainnet is
  [`deployments/mainnet.verify.txt`](deployments/mainnet.verify.txt). Both are
  copied unchanged from the deploy. Their `contracts/...` paths and
  `source.gitCommit` refer to Remura's private deployment repository, where
  this suite lived under `contracts/`; here it is at the repository root.

## Layout

| Path | What it is | Upstream (OpenZeppelin v0.8.0, `ddc327e`) |
|---|---|---|
| `verifier/` | `remura_confidential_verifier.wasm` (deployed) | `examples/confidential/verifier` |
| `auditor/` | `remura_confidential_auditor.wasm` (deployed) | `examples/confidential/auditor` |
| `token/` | `remura_confidential_token.wasm` (deployed) | `examples/confidential/compliant-token` |
| `allowlist/` | `remura_confidential_allowlist.wasm` (**built, not deployed** on mainnet) | `examples/confidential/allowlist-policy` |
| `vks/` | UltraHonk verification keys (`.vk.bin` as registered, `.vk.json` in bb `fields` form) | `packages/confidential/circuits/vks` |
| `Cargo.toml`, `Cargo.lock` | Workspace; every OpenZeppelin crate pinned by git to `ddc327e` | |
| `rust-toolchain.toml` | rustc 1.99.1, target `wasm32v1-none` | |
| `WASM_SHA256SUMS` | Expected wasm hashes | |
| `scripts/verify-build.sh` | Rebuild and check the hashes | |
| `deployments/` | Mainnet deployment record and post-deploy check | |

Each `src/*.rs` file is the upstream file with a five-line attribution header
added. The only other change is in `verifier/src/test.rs`, where the
`include_bytes!` path points at `vks/` instead of the upstream circuits
directory. Test code is not part of the wasm.

## Rebuild and verify

Requirements:

| Tool | Version | Notes |
|---|---|---|
| rustc | **1.99.1** | Pinned by `rust-toolchain.toml`; `rustup` installs it on first use. Embedded in the wasm `rsver` meta. |
| stellar-cli | **28.1.0** | `cargo install --locked stellar-cli --version 28.1.0`. Embedded in the wasm `cliver` meta, so another version gives other hashes. |
| Build host | **macOS arm64** | See [Reproducibility](#reproducibility). |
| `shasum`, `python3` | any | Used by `scripts/verify-build.sh` (hashing, reading `deployments/mainnet.json`). `shasum` ships with macOS; `python3` comes with the Xcode Command Line Tools. |

One command:

```bash
STELLAR=/path/to/stellar-28.1.0 scripts/verify-build.sh
```

It checks the toolchain versions, deletes `target/`, runs `stellar contract
build`, checks every wasm against `WASM_SHA256SUMS` and every key against
`vks/SHA256SUMS`, and checks the three deployed contracts against
`wasmHashes` in `deployments/mainnet.json`. To also download the live wasm of
the three contracts from mainnet (`stellar contract fetch`) and compare it with
the build, add `--onchain` and a mainnet RPC endpoint of your choice:

```bash
STELLAR=/path/to/stellar-28.1.0 RPC_URL=<mainnet RPC URL> scripts/verify-build.sh --onchain
```

By hand:

```bash
stellar contract build                                  # stellar-cli 28.1.0
(cd target/wasm32v1-none/release && shasum -a 256 -c ../../../WASM_SHA256SUMS)
(cd vks && shasum -a 256 -c SHA256SUMS)
cargo test                                              # OpenZeppelin's example tests
```

Independent checks that do not trust this repository:

- **The live wasm.** `stellar contract fetch --id <contract id> --rpc-url <mainnet RPC URL>
  --network-passphrase "Public Global Stellar Network ; September 2015" | shasum -a 256`,
  or the wasm hash Stellar Expert shows for each contract.
- **The upstream wasm.** In a clean clone of OpenZeppelin stellar-contracts at
  `v0.8.0`, with the same rustc and stellar-cli:
  `RUSTUP_TOOLCHAIN=1.99.1 stellar contract build --package confidential-verifier-example`
  (and `confidential-auditor-example`, `confidential-compliant-token-example`).
  Upstream's `rust-toolchain.toml` pins `channel = "stable"`, so force rustc
  1.99.1 (with `RUSTUP_TOOLCHAIN` or a `rustup override`), or the hashes will
  not match. The crate names differ, but the output is the same three hashes.
- **The verification keys.** `vks/SHA256SUMS` matches
  `packages/confidential/circuits/vks/` at `v0.8.0` byte for byte. The keys can
  be re-derived with OpenZeppelin's `scripts/extract_vks.sh` and
  `scripts/build_vk_bins.sh` using nargo 1.0.0-beta.11 and bb 0.87.0.

Expected hashes:

```
f6ca9bcf48d84f421bb487f0b521e3b091c608a1077662423ec951eff239f628  remura_confidential_verifier.wasm
b8b247677b7d8148a4f82fabebf787eb0a43f995373adb6cc6e9d3564952c137  remura_confidential_auditor.wasm
c8464491d0a9e1d3f0b26ec2d1a7d1fa8aae4601cacad8b732c935711a136cd3  remura_confidential_token.wasm
d6e83e94389ac10ea5efb55845448b3430e4eb28defc684b707ca0578d38c0e4  remura_confidential_allowlist.wasm
```

`stellar contract info meta --wasm <file>` shows, for each wasm:
`rsver 1.99.1`, `rssdkver 28.0.0#48d506712f964094d14176e2f0b02afcd1054567`,
`cliver 28.1.0#c0f4d0da891bbf214c08b8c5035ae6db80e9a3bd`.

### Reproducibility

Checked for this release (13 December 2026, macOS arm64, rustc 1.99.1,
stellar-cli 28.1.0 installed with `cargo install --locked`):

- `scripts/verify-build.sh --onchain` from a fresh clone: all four wasm match
  `WASM_SHA256SUMS`, and the three deployed contracts match both
  `deployments/mainnet.json` and the wasm fetched from mainnet.
- OpenZeppelin's own `confidential-{verifier,auditor,compliant-token,allowlist-policy}-example`
  packages, built from the `v0.8.0` tag with the same tools, give the same four hashes.
- `cargo test`: OpenZeppelin's 42 example tests pass.

General notes:

- The hashes reproduce on **macOS arm64** with rustc 1.99.1 and stellar-cli
  28.1.0, from a clean `target/` and from any checkout directory.
- **Linux does not reproduce the token.** In Remura's October 2026 build checks, with the same rustc and the official
  stellar-cli 28.1.0 Linux binary (linux/amd64 and linux/arm64), the verifier
  and auditor hashes match, but the token comes out as
  `c68042b3df7fb85c3416face2abe3f7d9a3c8e78796ec0c74197b9d5fd5cfbb2`. Metadata
  and spec are identical; the code differs by one inlining decision (147
  functions instead of 148). Use a macOS arm64 host to check the token.
- The deploy transactions were sent with stellar-cli 30.0.1
  (`toolchain.stellarCli` in `deployments/mainnet.json`). That CLI only
  uploaded the wasm. The wasm itself was built with 28.1.0, as its `cliver`
  meta shows.

## Configuration and roles on mainnet

All values below are in `deployments/mainnet.json` and were checked on chain
right after the deploy (`deployments/mainnet.verify.txt`).

| Contract | Role | Holder |
|---|---|---|
| Token | admin | `GCILSMVUOUEPYFNY5EDVBOL4P4YGELKZLMZOHL2VL5OD54NJG5BC5EZG` |
| Token | `config_manager` (compliance policy, SAC passthrough) | the admin |
| Token | `freezer` (freeze / unfreeze an account) | `GAVMP5AG4QK7O7GI67JUTO5MFB74TGDVHHI43KZW3LAXVGZAVR6IOISG` (a separate key) |
| Token | `clawback` | nobody |
| Auditor registry | admin and `manager` (register / rotate auditor keys) | the admin |
| Verifier | admin and `manager` | **renounced** (no admin, no manager) |

- **Admin.** One Stellar account, `GCILSMVU…5EZG`. It is being moved to a
  2-of-3 multisig with three independent key holders. An account's signers and
  thresholds are public on chain; check the current ones on
  [Stellar Expert](https://stellar.expert/explorer/public/account/GCILSMVUOUEPYFNY5EDVBOL4P4YGELKZLMZOHL2VL5OD54NJG5BC5EZG).
- **Verifier admin renounced, VK updates renounced.** The verifier's `manager`
  role and then its admin were renounced in the deploy. No verification key
  can be added or changed again; a key change needs a new verifier.
- **Five verification keys registered:** register (0), withdraw (1), transfer (2),
  spender_transfer (3), set_spender (4). Each was read back and matches `vks/`.
- **Clawback VK never registered.** The clawback circuit's key (circuit type
  100) is in `vks/` but was never registered, and now cannot be. So no
  clawback proof can verify, and confidential balances cannot be seized, even
  though the admin could grant the `clawback` role.
- **Compliance config:** `policy = null`, `sac_passthrough = true`. These
  contracts enforce no allowlist and no amount limit on mainnet; the pilot's
  access and amount limits are applied off chain. With SAC
  passthrough, every gated operation calls the USDC contract's `authorized()`,
  so a USDC trustline is required, and Circle freezing an account's USDC
  trustline also freezes its confidential balance.
- **Auditor key 0** (Grumpkin, `K_aud = k·H`) is registered. Whoever holds
  its secret (Remura) can decrypt transfer amounts and the sender's resulting
  balance, for all past and future transfers made under that key. The
  registry manager can rotate the key, which affects future transfers only.
- **Deployer** `GCNMJTDB…RBFS` holds no role on any of the three contracts
  (`deployments/mainnet.verify.txt`).
- No contract has an upgrade entry point, so deployed code cannot be changed in
  place.

## Security status

Read this before relying on these contracts.

- **Upstream code, used unchanged.** These are the confidential example
  contracts of [OpenZeppelin stellar-contracts v0.8.0](https://github.com/OpenZeppelin/stellar-contracts/releases/tag/v0.8.0),
  byte for byte (see the upstream wasm check above). Remura has not modified
  them and has not had them separately audited.
- **The OpenZeppelin v0.8.0 audit covers only part of this code.** OpenZeppelin
  published the
  [Stellar Contracts Library v0.8.0 Audit](https://github.com/OpenZeppelin/stellar-contracts/blob/v0.8.0/audits/Stellar%20Contracts%20Library%20v0.8.0%20Audit.pdf).
  Per OpenZeppelin's [audit index](https://github.com/OpenZeppelin/stellar-contracts/blob/main/audits/README.md),
  it is a **diff audit** of two commit ranges,
  [`fbfde38 → a5bd8cb`](https://github.com/OpenZeppelin/stellar-contracts/compare/fbfde388e1b72afa93d6b1c922067879b20e81db..a5bd8cbd3d0bb8efbd5cf5e2edf9734f87e47640)
  and [`9c5e279 → 2128f11`](https://github.com/OpenZeppelin/stellar-contracts/compare/9c5e279aa7efabf94ef84fdef29497ff13656e9d..2128f1184f94d1fc70d4ba5550c17b92dbd6e0bf).
  The confidential token code was added from May 2026 (first commits
  [#712](https://github.com/OpenZeppelin/stellar-contracts/pull/712) and
  [#715](https://github.com/OpenZeppelin/stellar-contracts/pull/715)) and was
  already in both base commits; no earlier audit in the index covers it. So
  only the confidential changes made between `9c5e279` and `2128f11` are in a
  listed range: compliance and seizure, the clawback circuit, and edits to the
  existing token, verifier and circuit code (the first range only touches a
  confidential test file). The confidential code as it stood
  at the base commits, including the core deposit, transfer and withdraw
  logic, the verifier key registry and the original circuits, was not audited
  as a whole. Changes merged
  after `2128f11` and before the v0.8.0 tag are also in no listed range:
  wiring the UltraHonk verifier ([#820](https://github.com/OpenZeppelin/stellar-contracts/pull/820)),
  the `stellar-confidential` crate split ([#922](https://github.com/OpenZeppelin/stellar-contracts/pull/922)),
  the compliant-token, allowlist-policy and factory examples ([#941](https://github.com/OpenZeppelin/stellar-contracts/pull/941)),
  the crates.io UltraHonk verifier ([#943](https://github.com/OpenZeppelin/stellar-contracts/pull/943))
  and passing G and H as witnesses ([#945](https://github.com/OpenZeppelin/stellar-contracts/pull/945)).
  We do not claim the deployed contracts were audited as such. Read the
  report's scope section for the exact coverage.
- **Verifier backend.** Proofs are checked by Nethermind's
  [`ultrahonk_soroban_verifier`](https://github.com/NethermindEth/rs-soroban-ultrahonk)
  **0.1.0** from crates.io (tag `ultrahonk_soroban_verifier-v0.1.0`, commit
  `9aae958`). Nethermind's README
  ([Audit status](https://github.com/NethermindEth/rs-soroban-ultrahonk#audit-status),
  [audits/](https://github.com/NethermindEth/rs-soroban-ultrahonk/tree/main/audits))
  says OpenZeppelin audited the repository at commit `661db07` (report dated
  18 September 2026: 5 Low, 6 Notes, no Critical/High/Medium, all resolved,
  fixes present from `15703c1`). The 0.1.0 tag descends from `15703c1`. It also
  contains other commits made after the audited revision.
- **Fixes in 0.1.1 that this deployment does not have.** 0.1.1 (tagged
  8 December 2026, on crates.io 9 December 2026, before this deploy on
  11 December) fixes two verifier bugs:
  - [#100](https://github.com/NethermindEth/rs-soroban-ultrahonk/pull/100)
    (issue [#60](https://github.com/NethermindEth/rs-soroban-ultrahonk/issues/60)):
    0.1.0 accepts a recursive proof without checking the inner proof (the
    pairing-point object is never checked).
  - [#101](https://github.com/NethermindEth/rs-soroban-ultrahonk/pull/101):
    0.1.0 accepts all-zero G1 points (the point at infinity), so a VK whose
    commitments are all zero would accept an all-zero proof.

  Remura's own assessment is that neither is exploitable against this
  deployment. None of the confidential circuits verifies a proof recursively,
  so no registered VK expects an inner proof (#100). The VK registry is sealed
  with the five OpenZeppelin keys above, none of which contains an all-zero or
  all-0xFF 64-byte point, and no one can register another key (#101). This
  assessment has not been reviewed by Nethermind or OpenZeppelin. Taking 0.1.1
  needs a new verifier deployment.
- **No zero-knowledge guarantee yet.** The proofs are the **non-ZK** flavour of
  UltraHonk, because the on-chain verifier only supports that flavour.
  Soundness does not depend on this, but a non-ZK proof does not mask the
  witness, so there is no guarantee about what a proof reveals of the private
  inputs. OpenZeppelin tracks the switch in
  [stellar-contracts#996](https://github.com/OpenZeppelin/stellar-contracts/issues/996).
- **Centralised control.** The admin key can grant any token role, so it can
  freeze accounts (by granting itself `freezer`), set a compliance policy that
  blocks operations (`config_manager`), force-revoke spender delegations (by
  granting `clawback`), and rotate the auditor key. With the clawback VK never
  registered, it cannot move funds out of confidential balances.

## License

MIT (see `LICENSE`). The contract sources and verification keys are
OpenZeppelin's (MIT); attribution and OpenZeppelin's license text are in
`NOTICE` and `THIRD-PARTY-LICENSES.md`, which also list the build
dependencies that are not redistributed here.
