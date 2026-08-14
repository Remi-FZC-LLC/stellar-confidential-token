//! Unit tests for the Remi token factory.
//!
//! Scope: the constructor wiring — that each of the four deployable-contract
//! WASM hashes is stored under the correct [`FactoryStorageKey`] slot, which is
//! the mapping the deploy paths read back via `read_wasm`.
//!
//! Deliberately left to the on-chain e2e: `deploy_token`,
//! `deploy_compliant_token`, and `deploy_policy_and_token` all call
//! `env.deployer()...deploy_v2(wasm_hash, args)`, which requires the child WASM
//! to be *installed on-chain* (via `stellar contract upload`). The factory crate
//! intentionally does not depend on the token/policy crates, so a real deploy
//! cannot be reproduced hermetically here — it is exercised by the console
//! repo's deploy scripts. What we can and do verify below is that the factory
//! stores and keys the four hashes correctly, so the deploy paths read the right
//! slot.
#![cfg(test)]
extern crate std;

use soroban_sdk::{BytesN, Env};

use crate::{FactoryStorageKey, RemiTokenFactory};

#[test]
fn constructor_stores_each_wasm_hash_in_its_own_slot() {
    let e = Env::default();
    let vanilla = BytesN::from_array(&e, &[0x11; 32]);
    let compliant = BytesN::from_array(&e, &[0x22; 32]);
    let allowlist = BytesN::from_array(&e, &[0x33; 32]);
    let blocklist = BytesN::from_array(&e, &[0x44; 32]);

    let id = e.register(
        RemiTokenFactory,
        (vanilla.clone(), compliant.clone(), allowlist.clone(), blocklist.clone()),
    );

    e.as_contract(&id, || {
        let s = e.storage().instance();
        assert_eq!(
            s.get::<_, BytesN<32>>(&FactoryStorageKey::VanillaTokenWasm),
            Some(vanilla)
        );
        assert_eq!(
            s.get::<_, BytesN<32>>(&FactoryStorageKey::CompliantTokenWasm),
            Some(compliant)
        );
        assert_eq!(
            s.get::<_, BytesN<32>>(&FactoryStorageKey::AllowListWasm),
            Some(allowlist)
        );
        assert_eq!(
            s.get::<_, BytesN<32>>(&FactoryStorageKey::BlockListWasm),
            Some(blocklist)
        );
    });
}
