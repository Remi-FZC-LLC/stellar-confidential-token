//! Remi confidential token — the compliance-gated variant.
//!
//! Identical to the vanilla [`remi-confidential-token`] wrapper but with the
//! upstream compliance extension wired in (`type Hooks = ComplianceHooks`).
//! Every operation is gated against the active [`ComplianceConfig`]:
//!
//! * frozen accounts are rejected;
//! * an optional external [`Policy`] contract (e.g. the sibling `allowlist` /
//!   `blocklist` policies) is consulted via `is_authorized`; and
//! * an optional SAC `authorized()` passthrough is enforced (`sac_passthrough`).
//!
//! The constructor binds the same three immutable collaborators as the vanilla
//! token (`underlying_asset`, `verifier`, `auditor`) and additionally sets an
//! `owner` and writes the initial [`ComplianceConfig`]. Writing a config at
//! construction is what makes compliance *active*: the hooks short-circuit to a
//! no-op whenever no config is present, so even a policy-free config is required
//! for `freeze` to take effect.
//!
//! Access control is `ownable`: the three admin methods carry `#[only_owner]`,
//! which requires the stored owner's authorization. The trait's `operator`
//! parameter is the documented caller and is not itself trusted — the owner
//! gate is what authorizes the call.
//!
//! ## USDC note
//!
//! With Circle's testnet USDC as the underlying, `sac_passthrough = true` makes
//! every gated op additionally require the participant to be `authorized()` by
//! the USDC SAC — i.e. to hold an established USDC trustline. Set it to `false`
//! (as this constructor does by default) to rely on freeze + policy only, which
//! is the simplest correct configuration for the demo. The Remi console deploys
//! the **vanilla** token by default; this compliant variant is provided for the
//! regulated-asset path.
//!
//! # Not production ready
//!
//! The UltraHonk verifier backend and the circuits are **unaudited**. Testnet
//! only; do not deploy anywhere handling real value.
#![no_std]

use soroban_sdk::{contract, contractimpl, Address, Bytes, Env};
use stellar_access::ownable::{set_owner, Ownable};
use stellar_macros::only_owner;
// `ConfidentialAccount` / `SpenderDelegation` / `Bytes` back the generated
// `ConfidentialToken` bodies; `ComplianceConfig` backs the generated
// `ConfidentialCompliance` read endpoints. All must be in scope.
use stellar_tokens::confidential::{
    compliance::{
        storage as compliance_storage, ComplianceConfig, ComplianceHooks, ConfidentialCompliance,
    },
    storage as token_storage, ConfidentialAccount, ConfidentialToken, SpenderDelegation,
};

#[contract]
pub struct RemiCompliantToken;

#[contractimpl]
impl RemiCompliantToken {
    /// Binds the underlying SEP-41 asset, the verifier registry, and the
    /// auditor registry; freezes the address-as-field; sets the compliance
    /// `owner`; and activates compliance with the initial config.
    ///
    /// * `owner` — authorized to `freeze` / `unfreeze` and rotate the config.
    /// * `policy` — optional external [`Policy`] contract (allowlist /
    ///   blocklist / KYC). `None` enforces only freeze (+ SAC if enabled).
    #[allow(clippy::too_many_arguments)]
    pub fn __constructor(
        e: &Env,
        owner: Address,
        underlying_asset: Address,
        verifier: Address,
        auditor: Address,
        policy: Option<Address>,
    ) {
        set_owner(e, &owner);
        token_storage::set_underlying_asset(e, &underlying_asset);
        token_storage::set_verifier(e, &verifier);
        token_storage::set_auditor(e, &auditor);
        token_storage::set_address_as_field_element(e);
        // `sac_passthrough = false`: rely on freeze + optional policy, not on
        // the underlying SAC's `authorized()` flag. See the USDC note above.
        compliance_storage::set_compliance_config(
            e,
            &ComplianceConfig { policy, sac_passthrough: false },
        );
    }
}

#[contractimpl(contracttrait)]
impl ConfidentialToken for RemiCompliantToken {
    type Hooks = ComplianceHooks;
}

#[contractimpl(contracttrait)]
impl ConfidentialCompliance for RemiCompliantToken {
    /// Marks `account` as frozen. Owner-gated.
    #[only_owner]
    fn freeze(e: &Env, account: Address, _operator: Address) {
        compliance_storage::freeze(e, &account);
    }

    /// Clears the frozen flag on `account`. Owner-gated.
    #[only_owner]
    fn unfreeze(e: &Env, account: Address, _operator: Address) {
        compliance_storage::unfreeze(e, &account);
    }

    /// Atomically replaces the compliance configuration. Owner-gated.
    #[only_owner]
    fn set_compliance_config(e: &Env, config: ComplianceConfig, _operator: Address) {
        compliance_storage::set_compliance_config(e, &config);
    }
}

#[contractimpl(contracttrait)]
impl Ownable for RemiCompliantToken {}

#[cfg(test)]
mod test;
