//! Remi auditor-key registry.
//!
//! Stores Grumpkin auditor public keys indexed by a `u32` `auditor_id`. The
//! confidential token queries `get_key` on every operation that produces an
//! auditor ciphertext (`withdraw`, `confidential_transfer`, and the spender
//! ops), so a designated auditor holding the matching secret scalar can decrypt
//! transacted amounts off-chain.
//!
//! A key is a Grumpkin affine point encoded as [`BytesN<64>`] (`be(x) || be(y)`,
//! each coordinate a 32-byte big-endian canonical `F_r` representative). The
//! upstream storage layer rejects the identity point and any off-curve or
//! non-canonical encoding. Remi's deployment registers a single wrapper-wide
//! key at `auditor_id = 0`, generated fresh at deploy time
//! (`K_aud = a·H`, `a` a random `F_r` scalar, `H` the Grumpkin generator).
//!
//! Key management (`register` / `rotate`) is gated behind a `manager` role.
//!
//! # Not production ready
//!
//! Part of an unaudited confidential-token suite. Testnet only.
#![no_std]

// `Vec` is named only inside the default `AccessControl` trait-method bodies
// that `#[contractimpl(contracttrait)]` generates, so it must be in scope here.
use soroban_sdk::{contract, contractimpl, symbol_short, Address, BytesN, Env, Symbol, Vec};
use stellar_access::access_control::{self as access_control, AccessControl};
use stellar_macros::only_role;
use stellar_tokens::confidential::auditor::{storage as auditor, ConfidentialAuditor};

const MANAGER_ROLE: Symbol = symbol_short!("manager");

#[contract]
pub struct RemiAuditorRegistry;

#[contractimpl]
impl RemiAuditorRegistry {
    /// `admin` owns the access-control root; `manager` is granted the role that
    /// may register and rotate auditor keys.
    pub fn __constructor(e: &Env, admin: Address, manager: Address) {
        access_control::set_admin(e, &admin);
        access_control::grant_role_no_auth(e, &manager, &MANAGER_ROLE, &admin);
    }
}

#[contractimpl(contracttrait)]
impl ConfidentialAuditor for RemiAuditorRegistry {
    /// Register the auditor public key `point` under `auditor_id`. Manager-only.
    #[only_role(operator, "manager")]
    fn register_key(e: &Env, auditor_id: u32, point: BytesN<64>, operator: Address) {
        auditor::register_key(e, auditor_id, &point);
    }

    /// Rotate the auditor public key stored under `auditor_id`. Manager-only.
    #[only_role(operator, "manager")]
    fn rotate_key(e: &Env, auditor_id: u32, new_point: BytesN<64>, operator: Address) {
        auditor::rotate_key(e, auditor_id, &new_point);
    }
}

#[contractimpl(contracttrait)]
impl AccessControl for RemiAuditorRegistry {}

#[cfg(test)]
mod test;
