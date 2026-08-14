//! Remi proof-verifier registry.
//!
//! Stores one UltraHonk verification key per [`CircuitType`] and exposes
//! `verify_proof`, which the confidential token calls cross-contract on every
//! proof-carrying operation (`register`, `withdraw`, `confidential_transfer`,
//! and the spender ops). `verify_proof` and `get_verification_key` use the
//! upstream trait's default implementations, which run the UltraHonk backend
//! from Nethermind's `rs-soroban-ultrahonk`. Because that backend uses a
//! keccak256 Fiat–Shamir transcript, the registered keys and all proofs MUST be
//! generated with a keccak transcript (`bb`'s `--oracle_hash keccak`).
//!
//! Verification-key management (`register` / `update`) is gated behind a
//! `manager` role via the access-control library.
//!
//! # Not production ready
//!
//! `update_verification_key` is soundness-critical: a wrong key makes the
//! verifier accept forged proofs. This contract gates it behind the same
//! `manager` role as registration for operational convenience; a production
//! deployment should ship verification keys immutably, or behind a
//! multisig + timelock.
#![no_std]

// `Vec` is named only inside the default `AccessControl` trait-method bodies
// that `#[contractimpl(contracttrait)]` generates, so it must be in scope here.
use soroban_sdk::{contract, contractimpl, symbol_short, Address, Bytes, Env, Symbol, Vec};
use stellar_access::access_control::{self as access_control, AccessControl};
use stellar_macros::only_role;
use stellar_tokens::confidential::verifier::{
    storage as verifier, CircuitType, ConfidentialVerifier,
};

const MANAGER_ROLE: Symbol = symbol_short!("manager");

#[contract]
pub struct RemiProofVerifier;

#[contractimpl]
impl RemiProofVerifier {
    /// `admin` owns the access-control root; `manager` is granted the role that
    /// may register and update verification keys.
    pub fn __constructor(e: &Env, admin: Address, manager: Address) {
        access_control::set_admin(e, &admin);
        access_control::grant_role_no_auth(e, &manager, &MANAGER_ROLE, &admin);
    }
}

#[contractimpl(contracttrait)]
impl ConfidentialVerifier for RemiProofVerifier {
    /// Register the UltraHonk verification key for `circuit_type`. Manager-only.
    #[only_role(operator, "manager")]
    fn register_verification_key(e: &Env, circuit_type: CircuitType, vk: Bytes, operator: Address) {
        verifier::register_verification_key(e, circuit_type, &vk);
    }

    /// Replace the verification key for `circuit_type`. Manager-only.
    /// Soundness-critical — see the module-level warning.
    #[only_role(operator, "manager")]
    fn update_verification_key(
        e: &Env,
        circuit_type: CircuitType,
        new_vk: Bytes,
        operator: Address,
    ) {
        verifier::update_verification_key(e, circuit_type, &new_vk);
    }
}

#[contractimpl(contracttrait)]
impl AccessControl for RemiProofVerifier {}

#[cfg(test)]
mod test;
