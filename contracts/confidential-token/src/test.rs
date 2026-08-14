//! Unit tests for the vanilla Remi confidential-token wrapper.
//!
//! This crate's entire value-add is the constructor: it binds the three
//! immutable collaborators (underlying asset, verifier registry, auditor
//! registry) and freezes the address-as-field element. Everything else
//! (register/deposit/merge/withdraw/confidential_transfer + reads) is the
//! upstream `ConfidentialToken` with `NoHooks`.
//!
//! The proof-carrying entry points need a real UltraHonk proof + verifier and
//! are covered by the console repo's on-chain e2e (prove-sponsored.mts). Here we
//! assert only the wiring we control.
#![cfg(test)]
extern crate std;

use soroban_sdk::{testutils::Address as _, Address, Env};
use stellar_tokens::confidential::storage as token_storage;

use crate::RemiConfidentialToken;

#[test]
fn constructor_binds_collaborators_and_address_field() {
    let e = Env::default();
    let underlying = Address::generate(&e);
    let verifier = Address::generate(&e);
    let auditor = Address::generate(&e);

    let id = e.register(
        RemiConfidentialToken,
        (underlying.clone(), verifier.clone(), auditor.clone()),
    );

    e.as_contract(&id, || {
        assert_eq!(token_storage::get_underlying_asset(&e), underlying);
        assert_eq!(token_storage::get_verifier(&e), verifier);
        assert_eq!(token_storage::get_auditor(&e), auditor);
        // The address-as-field element must be set exactly once at construction;
        // this getter panics (failing the test) if it was never written.
        let _ = token_storage::get_address_as_field_element(&e);
    });
}
