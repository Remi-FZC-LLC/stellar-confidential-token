# Deploy runbook (testnet)

Ordered commands to build and deploy the Remi confidential-token suite to
Stellar testnet with **Circle testnet USDC** as the underlying asset. Nothing
here has been run yet — deploy is a deliberate, separate step.

Network: `testnet` · RPC: `https://soroban-testnet.stellar.org` ·
friendbot: `https://friendbot.stellar.org` ·
USDC issuer: `GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5`

## 0. Prerequisites
- `stellar` CLI ≥ 25.2 (tested with 27.1.0), `node` ≥ 20, `xxd`.
- Rust stable + `wasm32v1-none` (pinned by `rust-toolchain.toml`).

## 1. Build the contracts
```bash
./scripts/build.sh
```
Compiles all seven crates with `stellar contract build` and prints each wasm's
size against the 128 KB limit.

## 2. Import the deployer identity (USER STEP — mnemonic handoff)
The deployer is the admin/manager of the verifier + auditor registries. Import
it from the handed-off 24-word mnemonic:
```bash
stellar keys add remi-deployer --seed-phrase      # paste the mnemonic when prompted
# — or, for a throwaway test deployer:
stellar keys generate remi-deployer --network testnet --fund
```

## 3. Deploy the suite
```bash
./scripts/deploy.sh
```
This will, in order:
1. friendbot-fund the deployer;
2. ensure the **USDC SAC** exists and use it as the underlying;
3. deploy `proof-verifier`, `auditor-registry`, `allowlist`, `blocklist`, and the
   vanilla `confidential-token`;
4. register the six UltraHonk verification keys (keccak transcript);
5. generate a **fresh Grumpkin auditor key**, register it at id 0, and write the
   secret to `deployments/auditor-key.testnet.json` (gitignored);
6. upload the child wasms and deploy the `token-factory`;
7. stand up the **operator treasury** (a `remi-operator` identity + USDC trustline);
8. write `deployments/testnet.json`.

Override any of `NETWORK`, `RPC_URL`, `USDC_ISSUER`, `DEPLOYER`, `OPERATOR` via
env vars.

## 4. Top up the operator treasury (USER STEP — Circle faucet)
`deploy.sh` prints the operator address. Send it testnet USDC:
- https://faucet.circle.com → **Stellar Testnet** → paste the operator address.
- Suggested: **1000 USDC** (covers many demo runs).

## 5. Fund the demo user Alice
```bash
./scripts/fund-alice.sh
```
Gives Alice a USDC trustline and pays her USDC from the operator treasury
(default 100 USDC; override with `ALICE_USDC_STROOPS`, in 7-decimal stroops).

## Outputs
- `deployments/testnet.json` — all contract addresses, wasm hashes, the auditor
  **public** key, the underlying USDC SAC, and the operator treasury address.
- `deployments/auditor-key.testnet.json` — the auditor **secret** (gitignored).
  Keep it offline; whoever holds it can decrypt every transfer's auditor
  ciphertext.

## What the client (Remi console) does next
Registering (`register`), depositing, merging, transferring, and withdrawing all
require client-side witness building + UltraHonk proof generation (keccak
transcript) — that lives in the Remi console / SDK, not in these shell scripts.
The scripts stop exactly at "the suite is deployed and Alice holds USDC."
