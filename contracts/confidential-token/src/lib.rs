//! Remi confidential token — the vanilla wrapper.
//!
//! A thin, deployable Soroban contract that instantiates OpenZeppelin's
//! `ConfidentialToken` from `stellar-tokens` with **no** extension hooks
//! (`type Hooks = NoHooks`). All the confidential logic — Pedersen-committed
//! spendable/receiving balances on the Grumpkin curve, the on-chain UltraHonk
//! proof checks for `register` / `withdraw` / `confidential_transfer`, the
//! `deposit` / `merge` flows, and the dual auditor ciphertexts — lives in the
//! upstream library. This crate only wires the three collaborators together at
//! construction and re-exports the trait surface.
//!
//! The constructor binds three immutable collaborators plus the contract's own
//! address-as-field value:
//!
//! * `underlying_asset` — the SEP-41 token whose reserves back every
//!   confidential balance. It MUST have exact-transfer semantics (no
//!   fee-on-transfer, no rebasing). For the Remi deployment this is the
//!   Stellar Asset Contract (SAC) for Circle's testnet USDC.
//! * `verifier` — the proof-verifier registry ([`crate`-sibling
//!   `remi-proof-verifier`]) holding one UltraHonk verification key per circuit
//!   type. Queried cross-contract on every proof-carrying operation.
//! * `auditor` — the auditor-key registry (`remi-auditor-registry`) holding the
//!   Grumpkin auditor public keys, indexed by `auditor_id`.
//!
//! `set_address_as_field_element` freezes the Poseidon2 image of this
//! contract's own address; it is the domain separator baked into every
//! account's viewing key, so it must be set exactly once at construction.
//!
//! # Not production ready
//!
//! The UltraHonk verifier backend and the circuits behind the verification keys
//! are **unaudited**. Testnet only; do not deploy anywhere handling real value.
#![no_std]

use soroban_sdk::{contract, contractimpl, Address, Bytes, Env};
// `ConfidentialAccount` / `SpenderDelegation` / `Bytes` are named only inside
// the default trait-method bodies that `#[contractimpl(contracttrait)]`
// generates for the read endpoints and proof-carrying entry points, so they
// must be in scope even though this file does not reference them directly.
use stellar_tokens::confidential::{
    storage as token_storage, ConfidentialAccount, ConfidentialToken, NoHooks, SpenderDelegation,
};

#[contract]
pub struct RemiConfidentialToken;

#[contractimpl]
impl RemiConfidentialToken {
    /// Binds the underlying SEP-41 asset, the verifier registry, and the
    /// auditor registry, then freezes the address-as-field element used to
    /// domain-separate every account's viewing key.
    pub fn __constructor(e: &Env, underlying_asset: Address, verifier: Address, auditor: Address) {
        token_storage::set_underlying_asset(e, &underlying_asset);
        token_storage::set_verifier(e, &verifier);
        token_storage::set_auditor(e, &auditor);
        token_storage::set_address_as_field_element(e);
    }
}

// Bring in the full ConfidentialToken entry-point surface with no hooks. The
// macro generates `register` / `deposit` / `merge` / `withdraw` /
// `confidential_transfer`, the spender-delegation ops, and the read endpoints.
#[contractimpl(contracttrait)]
impl ConfidentialToken for RemiConfidentialToken {
    type Hooks = NoHooks;
}

#[cfg(test)]
mod test;
