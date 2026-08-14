//! Unit tests for the Remi blocklist policy wrapper.
//!
//! Scope: constructor owner wiring, the owner-gated block/unblock mutations,
//! and the `Policy::is_authorized` predicate the compliant token consults
//! cross-contract. Fully hermetic — no proofs or network involved.
#![cfg(test)]
extern crate std;

use soroban_sdk::{
    testutils::{Address as _, MockAuth, MockAuthInvoke},
    Address, Env, IntoVal,
};

use crate::{RemiBlocklist, RemiBlocklistClient};

fn setup<'a>(e: &'a Env) -> (Address, RemiBlocklistClient<'a>) {
    let owner = Address::generate(e);
    let id = e.register(RemiBlocklist, (owner.clone(),));
    (owner, RemiBlocklistClient::new(e, &id))
}

#[test]
fn constructor_sets_owner_and_default_is_not_blocked() {
    let e = Env::default();
    let (owner, client) = setup(&e);

    assert_eq!(client.get_owner(), Some(owner));
    // Blocklist semantics: an address is authorized until explicitly blocked.
    assert!(!client.blocked(&Address::generate(&e)));
}

#[test]
fn owner_can_block_and_unblock() {
    let e = Env::default();
    e.mock_all_auths();
    let (_owner, client) = setup(&e);
    let user = Address::generate(&e);

    client.block(&user);
    assert!(client.blocked(&user));
    client.unblock(&user);
    assert!(!client.blocked(&user));
}

#[test]
fn is_authorized_tracks_block_state() {
    let e = Env::default();
    e.mock_all_auths();
    let (_owner, client) = setup(&e);
    let user = Address::generate(&e);
    let token = Address::generate(&e); // `token` arg is ignored by this registry

    // Not blocked -> authorized.
    assert!(client.is_authorized(&user, &token));
    client.block(&user);
    // Blocked -> not authorized.
    assert!(!client.is_authorized(&user, &token));
}

#[test]
#[should_panic] // owner never authorized -> #[only_owner] rejects
fn block_by_non_owner_is_rejected() {
    let e = Env::default();
    let (_owner, client) = setup(&e);
    let stranger = Address::generate(&e);
    let user = Address::generate(&e);

    // Authorize only the stranger; the owner gate still rejects.
    e.mock_auths(&[MockAuth {
        address: &stranger,
        invoke: &MockAuthInvoke {
            contract: &client.address,
            fn_name: "block",
            args: (user.clone(),).into_val(&e),
            sub_invokes: &[],
        },
    }]);

    client.block(&user);
}
