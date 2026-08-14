//! Unit tests for the Remi proof-verifier wrapper.
//!
//! Scope: these cover the wrapper logic *we* wrote — the `manager`-role access
//! control around verification-key registration/update and the storage
//! round-trip — not the upstream UltraHonk verification backend.
//!
//! `verify_proof` itself is deliberately *not* exercised here: it needs a real
//! packed UltraHonk verification key plus a matching proof, which can only be
//! produced off-chain and checked against the Nethermind backend. That full
//! path is covered by the on-chain e2e proof scripts in the console repo
//! (`prove-sponsored.mts`). Everything around it — who may register/update a
//! key, duplicate/missing-key handling, and read-back — is unit-tested below.
#![cfg(test)]
extern crate std;

use soroban_sdk::{testutils::Address as _, Address, Bytes, Env};
use stellar_tokens::confidential::verifier::CircuitType;

use crate::{RemiProofVerifier, RemiProofVerifierClient};

fn setup<'a>(e: &'a Env) -> (Address, Address, RemiProofVerifierClient<'a>) {
    let admin = Address::generate(e);
    let manager = Address::generate(e);
    let id = e.register(RemiProofVerifier, (admin.clone(), manager.clone()));
    let client = RemiProofVerifierClient::new(e, &id);
    (admin, manager, client)
}

fn vk(e: &Env, seed: u8) -> Bytes {
    // The wrapper stores the VK bytes verbatim (no structural inspection until
    // verify_proof), so an opaque blob is a faithful stand-in for storage tests.
    Bytes::from_array(e, &[seed, seed.wrapping_add(1), seed.wrapping_add(2), 0xAB])
}

#[test]
fn manager_registers_and_key_round_trips() {
    let e = Env::default();
    e.mock_all_auths();
    let (_admin, manager, client) = setup(&e);
    let key = vk(&e, 0x10);

    client.register_verification_key(&CircuitType::Register, &key, &manager);
    // The manager's authorization was actually required for the write. Assert
    // this immediately: any later client call (even a read) resets `e.auths()`.
    assert!(!e.auths().is_empty());

    assert_eq!(client.get_verification_key(&CircuitType::Register), key);
}

#[test]
fn manager_updates_key_in_place() {
    let e = Env::default();
    e.mock_all_auths();
    let (_admin, manager, client) = setup(&e);
    let key1 = vk(&e, 0x20);
    let key2 = vk(&e, 0x30);

    client.register_verification_key(&CircuitType::Withdraw, &key1, &manager);
    client.update_verification_key(&CircuitType::Withdraw, &key2, &manager);

    assert_eq!(client.get_verification_key(&CircuitType::Withdraw), key2);
}

#[test]
fn keys_are_kept_per_circuit_type() {
    let e = Env::default();
    e.mock_all_auths();
    let (_admin, manager, client) = setup(&e);
    let reg = vk(&e, 0x01);
    let wit = vk(&e, 0x02);

    client.register_verification_key(&CircuitType::Register, &reg, &manager);
    client.register_verification_key(&CircuitType::Withdraw, &wit, &manager);

    assert_eq!(client.get_verification_key(&CircuitType::Register), reg);
    assert_eq!(client.get_verification_key(&CircuitType::Withdraw), wit);
}

// ---- access control: only the `manager` role may register/update ----

#[test]
#[should_panic(expected = "Error(Contract, #2000)")] // AccessControlError::Unauthorized
fn register_by_non_manager_is_rejected() {
    let e = Env::default();
    e.mock_all_auths(); // auth is mocked, so the *role* check is what rejects
    let (_admin, _manager, client) = setup(&e);
    let stranger = Address::generate(&e);

    client.register_verification_key(&CircuitType::Register, &vk(&e, 0x40), &stranger);
}

#[test]
#[should_panic(expected = "Error(Contract, #2000)")] // AccessControlError::Unauthorized
fn update_by_non_manager_is_rejected() {
    let e = Env::default();
    e.mock_all_auths();
    let (_admin, manager, client) = setup(&e);
    let stranger = Address::generate(&e);
    client.register_verification_key(&CircuitType::Register, &vk(&e, 0x50), &manager);

    client.update_verification_key(&CircuitType::Register, &vk(&e, 0x60), &stranger);
}

#[test]
#[should_panic] // manager holds the role but did not authorize -> require_auth fails
fn register_without_operator_auth_is_rejected() {
    let e = Env::default();
    // No auth mocked at all: the role check passes for `manager`, but the
    // `#[only_role]`-injected `operator.require_auth()` then fails.
    let (_admin, manager, client) = setup(&e);

    client.register_verification_key(&CircuitType::Register, &vk(&e, 0x70), &manager);
}

// ---- storage / error paths around the registry ----

#[test]
#[should_panic(expected = "Error(Contract, #3400)")] // VerifierError::VerificationKeyAlreadyRegistered
fn registering_same_circuit_twice_is_rejected() {
    let e = Env::default();
    e.mock_all_auths();
    let (_admin, manager, client) = setup(&e);
    client.register_verification_key(&CircuitType::Register, &vk(&e, 0x01), &manager);

    client.register_verification_key(&CircuitType::Register, &vk(&e, 0x02), &manager);
}

#[test]
#[should_panic(expected = "Error(Contract, #3401)")] // VerifierError::VerificationKeyNotRegistered
fn updating_unregistered_circuit_is_rejected() {
    let e = Env::default();
    e.mock_all_auths();
    let (_admin, manager, client) = setup(&e);

    client.update_verification_key(&CircuitType::Transfer, &vk(&e, 0x01), &manager);
}

#[test]
#[should_panic(expected = "Error(Contract, #3401)")] // VerifierError::VerificationKeyNotRegistered
fn getting_unregistered_circuit_is_rejected() {
    let e = Env::default();
    let (_admin, _manager, client) = setup(&e);

    let _ = client.get_verification_key(&CircuitType::SetSpender);
}
