//! Unit tests for the Remi auditor-registry wrapper.
//!
//! Scope: the wrapper logic *we* wrote — the `manager`-role access control
//! around key registration/rotation and the read-back — plus the point
//! validation the upstream storage layer enforces on every write (identity and
//! off-curve rejection), which our wrapper delegates to.
//!
//! No off-chain auditor secret is needed here: registration only stores the
//! Grumpkin *public* point. The end-to-end path where the confidential token
//! actually queries `get_key` to build an auditor ciphertext is covered by the
//! console repo's on-chain e2e scripts.
#![cfg(test)]
extern crate std;

use soroban_sdk::{testutils::Address as _, Address, BytesN, Env};

use crate::{RemiAuditorRegistry, RemiAuditorRegistryClient};

/// Grumpkin generator `G = (1, Y)` — the canonical on-curve point shipped with
/// `ark-grumpkin`, encoded `be(x) || be(y)`. Reused verbatim from the upstream
/// auditor test fixtures so these tests don't depend on `ark-grumpkin`.
const GRUMPKIN_G_BYTES: [u8; 64] = [
    // x = 1 (32-byte big-endian)
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
    // y (32-byte big-endian)
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0xcf, 0x13, 0x5e, 0x75, 0x06, 0xa4, 0x5d, 0x63,
    0x2d, 0x27, 0x0d, 0x45, 0xf1, 0x18, 0x12, 0x94, 0x83, 0x3f, 0xc4, 0x8d, 0x82, 0x3f, 0x27, 0x2c,
];

/// A second, distinct on-curve point (`2G`), precomputed off-chain by doubling
/// the generator on the real Grumpkin curve — used to exercise rotation.
const GRUMPKIN_2G_BYTES: [u8; 64] = [
    // x (32-byte big-endian)
    0x06, 0xce, 0x1b, 0x08, 0x27, 0xaa, 0xfa, 0x85, 0xdd, 0xeb, 0x49, 0xcd, 0xaa, 0x36, 0x30, 0x6d,
    0x19, 0xa7, 0x4c, 0xaa, 0x31, 0x1e, 0x13, 0xd4, 0x6d, 0x8b, 0xc6, 0x88, 0xcd, 0xbf, 0xff, 0xfe,
    // y (32-byte big-endian)
    0x1c, 0x12, 0x2f, 0x81, 0xa3, 0xa1, 0x49, 0x64, 0x90, 0x9e, 0xde, 0x0b, 0xa2, 0xa6, 0x85, 0x5f,
    0xc9, 0x3f, 0xaf, 0x6f, 0xa1, 0xa7, 0x88, 0xbf, 0x46, 0x7b, 0xe7, 0xe7, 0xa4, 0x3f, 0x80, 0xac,
];

fn setup<'a>(e: &'a Env) -> (Address, Address, RemiAuditorRegistryClient<'a>) {
    let admin = Address::generate(e);
    let manager = Address::generate(e);
    let id = e.register(RemiAuditorRegistry, (admin.clone(), manager.clone()));
    let client = RemiAuditorRegistryClient::new(e, &id);
    (admin, manager, client)
}

fn generator(e: &Env) -> BytesN<64> {
    BytesN::from_array(e, &GRUMPKIN_G_BYTES)
}

#[test]
fn manager_registers_and_key_round_trips() {
    let e = Env::default();
    e.mock_all_auths();
    let (_admin, manager, client) = setup(&e);
    let point = generator(&e);

    client.register_key(&0u32, &point, &manager);
    // Manager authorization was actually required for the write (assert before
    // any later client call resets `e.auths()`).
    assert!(!e.auths().is_empty());

    assert_eq!(client.get_key(&0u32), point);
}

#[test]
fn manager_rotates_key_in_place() {
    let e = Env::default();
    e.mock_all_auths();
    let (_admin, manager, client) = setup(&e);
    let old = generator(&e);
    let new = BytesN::from_array(&e, &GRUMPKIN_2G_BYTES);

    client.register_key(&0u32, &old, &manager);
    client.rotate_key(&0u32, &new, &manager);

    assert_eq!(client.get_key(&0u32), new);
}

// ---- access control: only the `manager` role may register/rotate ----

#[test]
#[should_panic(expected = "Error(Contract, #2000)")] // AccessControlError::Unauthorized
fn register_by_non_manager_is_rejected() {
    let e = Env::default();
    e.mock_all_auths();
    let (_admin, _manager, client) = setup(&e);
    let stranger = Address::generate(&e);

    client.register_key(&0u32, &generator(&e), &stranger);
}

#[test]
#[should_panic(expected = "Error(Contract, #2000)")] // AccessControlError::Unauthorized
fn rotate_by_non_manager_is_rejected() {
    let e = Env::default();
    e.mock_all_auths();
    let (_admin, manager, client) = setup(&e);
    let stranger = Address::generate(&e);
    client.register_key(&0u32, &generator(&e), &manager);

    client.rotate_key(&0u32, &BytesN::from_array(&e, &GRUMPKIN_2G_BYTES), &stranger);
}

#[test]
#[should_panic] // role holder, but no authorization mocked -> require_auth fails
fn register_without_operator_auth_is_rejected() {
    let e = Env::default();
    let (_admin, manager, client) = setup(&e);

    client.register_key(&0u32, &generator(&e), &manager);
}

// ---- point validation delegated to the upstream storage layer ----

#[test]
#[should_panic(expected = "Error(Contract, #3302)")] // AuditorError::IdentityPoint
fn registering_identity_point_is_rejected() {
    let e = Env::default();
    e.mock_all_auths();
    let (_admin, manager, client) = setup(&e);

    client.register_key(&0u32, &BytesN::from_array(&e, &[0u8; 64]), &manager);
}

#[test]
#[should_panic(expected = "Error(Contract, #3303)")] // AuditorError::PointNotOnCurve
fn registering_off_curve_point_is_rejected() {
    let e = Env::default();
    e.mock_all_auths();
    let (_admin, manager, client) = setup(&e);

    // (x, y) = (1, 2): canonical but not on the Grumpkin curve.
    let mut buf = [0u8; 64];
    buf[31] = 1;
    buf[63] = 2;
    client.register_key(&0u32, &BytesN::from_array(&e, &buf), &manager);
}

// ---- storage / error paths around the registry ----

#[test]
#[should_panic(expected = "Error(Contract, #3300)")] // AuditorError::AuditorAlreadyRegistered
fn registering_same_id_twice_is_rejected() {
    let e = Env::default();
    e.mock_all_auths();
    let (_admin, manager, client) = setup(&e);
    client.register_key(&0u32, &generator(&e), &manager);

    client.register_key(&0u32, &BytesN::from_array(&e, &GRUMPKIN_2G_BYTES), &manager);
}

#[test]
#[should_panic(expected = "Error(Contract, #3301)")] // AuditorError::AuditorNotRegistered
fn rotating_unregistered_id_is_rejected() {
    let e = Env::default();
    e.mock_all_auths();
    let (_admin, manager, client) = setup(&e);

    client.rotate_key(&7u32, &generator(&e), &manager);
}

#[test]
#[should_panic(expected = "Error(Contract, #3301)")] // AuditorError::AuditorNotRegistered
fn getting_unregistered_id_is_rejected() {
    let e = Env::default();
    let (_admin, _manager, client) = setup(&e);

    let _ = client.get_key(&42u32);
}
