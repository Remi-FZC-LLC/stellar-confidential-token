//! Remi blocklist compliance policy.
//!
//! A standalone blocklist registry that plugs into the compliant confidential
//! token as an external authorization [`Policy`]: a `block`ed address is
//! denied. State is a single persistent flag per address; the block/unblock/
//! query logic is reused from `stellar_tokens::fungible::blocklist::BlockList`,
//! which is decoupled from any token transfer logic.
//!
//! The token consumes this contract through [`Policy::is_authorized`]: when set
//! as the compliance `policy`, the compliance hooks revert every gated op for a
//! blocked address. The `token` argument is ignored — the blocklist is global
//! to this registry instance.
//!
//! Mutations are owner-gated (`ownable`): the owner is set at construction and
//! `#[only_owner]` requires the owner's authorization. Ownership uses the
//! upstream two-step transfer (`transfer_ownership` + `accept_ownership`).
#![no_std]

use soroban_sdk::{contract, contractimpl, Address, Env};
use stellar_access::ownable::{set_owner, Ownable};
use stellar_macros::only_owner;
use stellar_tokens::confidential::compliance::Policy;
use stellar_tokens::fungible::blocklist::BlockList;

#[contract]
pub struct RemiBlocklist;

#[contractimpl]
impl RemiBlocklist {
    /// Sets the contract owner. Only the owner can `block` / `unblock`.
    pub fn __constructor(e: &Env, owner: Address) {
        set_owner(e, &owner);
    }

    /// Adds `user` to the blocklist. Idempotent.
    #[only_owner]
    pub fn block(e: &Env, user: Address) {
        BlockList::block_user(e, &user);
    }

    /// Removes `user` from the blocklist. Idempotent.
    #[only_owner]
    pub fn unblock(e: &Env, user: Address) {
        BlockList::unblock_user(e, &user);
    }

    /// Whether `account` is currently blocked.
    pub fn blocked(e: &Env, account: Address) -> bool {
        BlockList::blocked(e, &account)
    }
}

/// External authorization policy: an account is authorized iff it is not
/// blocked. Called cross-contract by the compliant token's compliance hooks.
#[contractimpl]
impl Policy for RemiBlocklist {
    fn is_authorized(e: Env, account: Address, _token: Address) -> bool {
        !BlockList::blocked(&e, &account)
    }
}

#[contractimpl(contracttrait)]
impl Ownable for RemiBlocklist {}

#[cfg(test)]
mod test;
