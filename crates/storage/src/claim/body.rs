//! The body of a step of a name claim, a `ceyx.name_claim` (CON-52.2), read and written
//! strictly.

use ceyx_contracts::document::{ContractName, Identifier};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    NameClaimContract, NameClaimDocument, NameClaimState, StepBody, read_name_claim,
    write_name_claim,
};

use crate::removal::strict::{BODY_VERSION, ContractLimits, state_body, state_document};
use crate::sequence::Step;
use crate::store::corrupt;

/// The limits of a `ceyx.name_claim` (CON-52.3): 1 KB, depth 1.
const CLAIM_LIMITS: ContractLimits = ContractLimits {
    bytes: 1_000,
    depth: 1,
};

/// What a step of a claim says (CON-52.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ClaimState {
    /// `claimed` by the item.
    Claimed(Identifier),
    /// `released`.
    Released,
}

/// What the state step `step` of a claim sequence says.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the step is not a `state` holding a `ceyx.name_claim` (CON-52.2).
pub(super) fn claim_state_of(step: &Step) -> Result<ClaimState, Failure> {
    let read = state_document(step, ContractName::NameClaim, CLAIM_LIMITS)?;
    let document = read_name_claim(&read).map_err(|_| corrupt())?;
    match (document.state, document.item) {
        (NameClaimState::Claimed, Some(item)) => Ok(ClaimState::Claimed(item)),
        (NameClaimState::Released, None) => Ok(ClaimState::Released),
        _ => Err(corrupt()),
    }
}

/// The body of a step that says `state` (CON-52.2).
///
/// # Errors
///
/// [`Failure::internal`] when the body would not read back, which its form excludes.
pub(super) fn claim_body(state: &ClaimState) -> Result<StepBody, Failure> {
    let (state, item) = match state {
        ClaimState::Claimed(item) => (NameClaimState::Claimed, Some(item.clone())),
        ClaimState::Released => (NameClaimState::Released, None),
    };
    let tree = write_name_claim(&NameClaimDocument {
        contract: NameClaimContract::CeyxNameClaim,
        contract_version: BODY_VERSION.to_owned(),
        item,
        state,
    });
    state_body(tree, ContractName::NameClaim, CLAIM_LIMITS, |read| {
        read_name_claim(read).is_ok()
    })
}
