//! Unit tests for the Remi compliant-token wrapper.
//!
//! Scope: the wrapper logic *we* wrote — constructor wiring of the immutable
//! collaborators + owner + active compliance config, and the owner-gated
//! freeze/unfreeze path — plus the compliance *predicate* (`gate_account`) that
//! `ComplianceHooks` runs inside every gated confidential operation.
//!
//! What is deliberately left to the on-chain e2e: a full `confidential_transfer`
//! (or deposit/withdraw) that actually drives the hook needs a real UltraHonk
//! proof + verifier, which cannot be produced hermetically. We instead exercise
//! the exact predicate the hook calls (`gate_account`) directly, and tie it to
//! our own `freeze()`. The end-to-end "frozen address cannot transfer" path is
//! covered by the console repo's `verify-freeze.mts`.
#![cfg(test)]
extern crate std;

use soroban_sdk::{
    contract, contractimpl,
    testutils::{Address as _, MockAuth, MockAuthInvoke},
    Address, Env, IntoVal,
};
use stellar_tokens::confidential::{
    compliance::{storage as compliance_storage, ComplianceConfig, Policy},
    storage as token_storage,
};

use crate::{RemiCompliantToken, RemiCompliantTokenClient};

/// A minimal external policy that denies everyone — used to exercise the policy
/// branch of the compliance gate without depending on the sibling policy crates.
#[contract]
struct DenyAllPolicy;

#[contractimpl]
impl Policy for DenyAllPolicy {
    fn is_authorized(_e: Env, _account: Address, _token: Address) -> bool {
        false
    }
}

/// Registers a freeze-only compliant token (policy = None). Returns
/// `(owner, contract_id, client)`.
fn setup<'a>(e: &'a Env) -> (Address, Address, RemiCompliantTokenClient<'a>) {
    let owner = Address::generate(e);
    let underlying = Address::generate(e);
    let verifier = Address::generate(e);
    let auditor = Address::generate(e);
    let id = e.register(
        RemiCompliantToken,
        (owner.clone(), underlying, verifier, auditor, None::<Address>),
    );
    let client = RemiCompliantTokenClient::new(e, &id);
    (owner, id, client)
}

#[test]
fn constructor_wires_collaborators_and_activates_compliance() {
    let e = Env::default();
    let owner = Address::generate(&e);
    let underlying = Address::generate(&e);
    let verifier = Address::generate(&e);
    let auditor = Address::generate(&e);

    let id = e.register(
        RemiCompliantToken,
        (owner.clone(), underlying.clone(), verifier.clone(), auditor.clone(), None::<Address>),
    );
    let client = RemiCompliantTokenClient::new(&e, &id);

    // Owner is set (Ownable).
    assert_eq!(client.get_owner(), Some(owner));
    // Compliance is *active*: a config is present even though it is policy-free.
    // This is what makes `freeze` take effect (the hook no-ops without a config).
    assert_eq!(
        client.compliance_config(),
        Some(ComplianceConfig { policy: None, sac_passthrough: false })
    );
    // Nobody is frozen initially.
    assert!(!client.is_frozen(&Address::generate(&e)));

    // The three immutable collaborators and the address-as-field element were
    // all bound at construction.
    e.as_contract(&id, || {
        assert_eq!(token_storage::get_underlying_asset(&e), underlying);
        assert_eq!(token_storage::get_verifier(&e), verifier);
        assert_eq!(token_storage::get_auditor(&e), auditor);
        // Panics (test fails) if the address-as-field element was never set.
        let _ = token_storage::get_address_as_field_element(&e);
    });
}

// ---- owner-gated freeze / unfreeze ----

#[test]
fn owner_can_freeze_and_unfreeze() {
    let e = Env::default();
    e.mock_all_auths();
    let (owner, _id, client) = setup(&e);
    let target = Address::generate(&e);

    assert!(!client.is_frozen(&target));
    client.freeze(&target, &owner);
    assert!(client.is_frozen(&target));
    client.unfreeze(&target, &owner);
    assert!(!client.is_frozen(&target));
}

#[test]
#[should_panic] // owner never authorized -> enforce_owner_auth() fails
fn freeze_without_owner_authorization_is_rejected() {
    let e = Env::default();
    let (_owner, _id, client) = setup(&e);
    let stranger = Address::generate(&e);
    let target = Address::generate(&e);

    // Authorize only the stranger. `#[only_owner]` gates on the *stored owner's*
    // authorization, not on the `operator` argument, so the call still fails —
    // demonstrating the operator parameter is not itself trusted.
    e.mock_auths(&[MockAuth {
        address: &stranger,
        invoke: &MockAuthInvoke {
            contract: &client.address,
            fn_name: "freeze",
            args: (target.clone(), stranger.clone()).into_val(&e),
            sub_invokes: &[],
        },
    }]);

    client.freeze(&target, &stranger);
}

#[test]
#[should_panic] // owner never authorized -> enforce_owner_auth() fails
fn set_compliance_config_without_owner_authorization_is_rejected() {
    let e = Env::default();
    let (_owner, _id, client) = setup(&e);
    let stranger = Address::generate(&e);
    let cfg = ComplianceConfig { policy: None, sac_passthrough: false };

    e.mock_auths(&[MockAuth {
        address: &stranger,
        invoke: &MockAuthInvoke {
            contract: &client.address,
            fn_name: "set_compliance_config",
            args: (cfg.clone(), stranger.clone()).into_val(&e),
            sub_invokes: &[],
        },
    }]);

    client.set_compliance_config(&cfg, &stranger);
}

// ---- the compliance predicate ComplianceHooks enforces ----

#[test]
#[should_panic(expected = "Error(Contract, #3601)")] // ComplianceError::AccountFrozen
fn frozen_account_is_blocked_by_the_compliance_gate() {
    let e = Env::default();
    e.mock_all_auths();
    let (owner, id, client) = setup(&e);
    let target = Address::generate(&e);

    // Freeze through OUR owner-gated entry point.
    client.freeze(&target, &owner);

    // `gate_account` is the exact predicate `ComplianceHooks` runs inside every
    // gated confidential op (deposit/withdraw/transfer/spender ops). Exercising
    // it directly proves the frozen address is rejected, without needing a real
    // UltraHonk proof. The full hook -> confidential_transfer wiring is covered
    // on-chain by the console repo's verify-freeze.mts.
    e.as_contract(&id, || {
        let cfg = compliance_storage::compliance_config(&e).unwrap();
        compliance_storage::gate_account(&e, &target, &cfg);
    });
}

#[test]
fn unfrozen_account_passes_the_compliance_gate() {
    let e = Env::default();
    let (_owner, id, _client) = setup(&e);
    let target = Address::generate(&e);

    // Freeze-only config (policy = None, sac_passthrough = false): a non-frozen
    // account clears every gate. Completing without a panic == the gate passed.
    e.as_contract(&id, || {
        let cfg = compliance_storage::compliance_config(&e).unwrap();
        compliance_storage::gate_account(&e, &target, &cfg);
    });
}

#[test]
#[should_panic(expected = "Error(Contract, #3602)")] // ComplianceError::NotAuthorizedByPolicy
fn policy_denied_account_is_blocked_by_the_compliance_gate() {
    let e = Env::default();
    e.mock_all_auths();
    let (owner, id, client) = setup(&e);

    // Bind an always-deny policy via the owner-gated config rotation, then check
    // that the gate consults it and rejects.
    let policy_id = e.register(DenyAllPolicy, ());
    client.set_compliance_config(
        &ComplianceConfig { policy: Some(policy_id), sac_passthrough: false },
        &owner,
    );

    let target = Address::generate(&e);
    e.as_contract(&id, || {
        let cfg = compliance_storage::compliance_config(&e).unwrap();
        compliance_storage::gate_account(&e, &target, &cfg);
    });
}
