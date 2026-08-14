//! Unit tests for the Remi allowlist policy wrapper.
//!
//! Scope: constructor owner wiring, the owner-gated allow/disallow mutations,
//! and the `Policy::is_authorized` predicate the compliant token consults
//! cross-contract. Fully hermetic — no proofs or network involved.
#![cfg(test)]
extern crate std;

use soroban_sdk::{
    testutils::{Address as _, MockAuth, MockAuthInvoke},
    Address, Env, IntoVal,
};

use crate::{RemiAllowlist, RemiAllowlistClient};

fn setup<'a>(e: &'a Env) -> (Address, RemiAllowlistClient<'a>) {
    let owner = Address::generate(e);
    let id = e.register(RemiAllowlist, (owner.clone(),));
    (owner, RemiAllowlistClient::new(e, &id))
}

#[test]
fn constructor_sets_owner_and_default_is_disallowed() {
    let e = Env::default();
    let (owner, client) = setup(&e);

    assert_eq!(client.get_owner(), Some(owner));
    // Allowlist semantics: an address is unauthorized until explicitly allowed.
    assert!(!client.allowed(&Address::generate(&e)));
}

#[test]
fn owner_can_allow_and_disallow() {
    let e = Env::default();
    e.mock_all_auths();
    let (_owner, client) = setup(&e);
    let user = Address::generate(&e);

    client.allow(&user);
    assert!(client.allowed(&user));
    client.disallow(&user);
    assert!(!client.allowed(&user));
}

#[test]
fn is_authorized_tracks_allow_state() {
    let e = Env::default();
    e.mock_all_auths();
    let (_owner, client) = setup(&e);
    let user = Address::generate(&e);
    let token = Address::generate(&e); // `token` arg is ignored by this registry

    // Not allowed -> not authorized.
    assert!(!client.is_authorized(&user, &token));
    client.allow(&user);
    // Allowed -> authorized.
    assert!(client.is_authorized(&user, &token));
}

#[test]
#[should_panic] // owner never authorized -> #[only_owner] rejects
fn allow_by_non_owner_is_rejected() {
    let e = Env::default();
    let (_owner, client) = setup(&e);
    let stranger = Address::generate(&e);
    let user = Address::generate(&e);

    // Authorize only the stranger; the owner gate still rejects.
    e.mock_auths(&[MockAuth {
        address: &stranger,
        invoke: &MockAuthInvoke {
            contract: &client.address,
            fn_name: "allow",
            args: (user.clone(),).into_val(&e),
            sub_invokes: &[],
        },
    }]);

    client.allow(&user);
}
