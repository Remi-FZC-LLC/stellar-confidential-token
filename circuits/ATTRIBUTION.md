# Circuit artifacts — provenance & attribution

These are **prebuilt, unmodified** zero-knowledge circuit artifacts, redistributed
from the OpenZeppelin confidential-token reference implementation under the MIT
License (© 2024 OpenZeppelin). We do not have the `nargo` + `bb` (Barretenberg)
toolchain in this environment, so we cannot recompile them here; we vendor the
compiled outputs and pin them, exactly as a downstream consumer of the protocol
would.

## Files

| Path | What it is |
|------|------------|
| `register.json`, `transfer.json`, `withdraw.json` | Compiled ACIR bytecode for the three proof-carrying on-chain circuits. Consumed by the client SDK (the Remi console) to solve witnesses and generate proofs. |
| `vks/register.vk.bin`, `vks/withdraw.vk.bin`, `vks/transfer.vk.bin`, `vks/set_spender.vk.bin`, `vks/revoke_spender.vk.bin`, `vks/spender_transfer.vk.bin` | The on-chain UltraHonk **verification keys**, one per `CircuitType`. These are the bytes registered into the `remi-proof-verifier` contract at deploy time (see `scripts/deploy.sh`). |
| `disclosure/disclose_sender.json`, `disclosure/disclose_recipient.json` | Compiled ACIR for the two off-chain selective-disclosure circuits (D-sender, D-recipient). |
| `disclosure/disclose_sender.vk.json`, `disclosure/disclose_recipient.vk.json` | Pinned verification keys (base64) for the disclosure circuits — the off-chain trust anchor the disclosure receiver checks against. |

## CircuitType → verification-key mapping

The `remi-proof-verifier` contract indexes keys by the upstream `CircuitType`
discriminant. The deploy script registers each `.vk.bin` under the matching id:

| `CircuitType` | discriminant | file |
|---------------|:---:|------|
| `Register` | 0 | `vks/register.vk.bin` |
| `Withdraw` | 1 | `vks/withdraw.vk.bin` |
| `Transfer` | 2 | `vks/transfer.vk.bin` |
| `SpenderTransfer` | 3 | `vks/spender_transfer.vk.bin` |
| `SetSpender` | 4 | `vks/set_spender.vk.bin` |
| `RevokeSpender` | 5 | `vks/revoke_spender.vk.bin` |

## Mandatory: keccak transcript

The on-chain verifier backend (`NethermindEth/rs-soroban-ultrahonk`) uses a
**keccak256 Fiat–Shamir transcript**. These verification keys were generated
with a keccak transcript (`bb`'s `--oracle_hash keccak`; the disclosure
`*.vk.json` files carry `"oracleHash": "keccak"` explicitly), and **every proof
submitted on-chain must also be generated with a keccak transcript** or
verification fails. This is a hard protocol invariant — do not regenerate these
keys with the default Poseidon/Pedersen transcript.

## Regenerating (out of scope here)

To rebuild from source you need `nargo` 1.0.0-beta.9 and `bb` 0.87.0 plus a
checkout of `OpenZeppelin/stellar-contracts @ feat/confidential-verifier-ultrahonk`
(the circuit sources live under `packages/tokens/src/confidential/circuits`).
That toolchain is intentionally not part of this repository.
