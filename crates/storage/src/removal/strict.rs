//! The bodies of the state steps of the library and of the work of one server, and the content
//! they name, read and written strictly within the limits of their contract (CON-48 to CON-61).

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, Node, ReadDocument,
    canonical_bytes, read_document,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{StepBody, StepKind};
use ceyx_text::normalization::is_nfc;

use crate::sequence::Step;
use crate::store::corrupt;

/// The one version this server writes and reads of each contract of this family.
pub(crate) const BODY_VERSION: &str = "1.0.0";

/// The limits of a contract (CON-1.13): its most bytes in canonical form and its depth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ContractLimits {
    /// The most bytes, KB and MB being 10^3 and 10^6 bytes.
    pub(crate) bytes: u64,
    /// The greatest depth, the root object being 1.
    pub(crate) depth: u32,
}

/// `bytes` read strictly as a `contract` of [`BODY_VERSION`] within `limits`, or `None`.
pub(crate) fn read_strict(
    bytes: &[u8],
    contract: ContractName,
    limits: ContractLimits,
) -> Option<ReadDocument> {
    let versions = [ContractVersion::parse(BODY_VERSION)?];
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(limits.bytes)?,
        depth: MaxDepth::new(limits.depth)?,
    };
    read_document(bytes, contract, &versions, limits, &is_nfc).ok()
}

/// The body of the state step `step`, read strictly as a `contract` within `limits`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the step is not a `state`, or its body is of another contract or not
/// a `contract` within `limits` (CON-37.3).
pub(crate) fn state_document(
    step: &Step,
    contract: ContractName,
    limits: ContractLimits,
) -> Result<ReadDocument, Failure> {
    let document = step.document();
    if document.kind != StepKind::State {
        return Err(corrupt());
    }
    let body = document.body.as_ref().ok_or_else(corrupt)?;
    if body.contract != contract.as_str() {
        return Err(corrupt());
    }
    read_strict(&canonical_bytes(&body.as_read), contract, limits).ok_or_else(corrupt)
}

/// Whether the state step `step` holds a body of `contract`, whatever its fields.
pub(crate) fn holds_contract(step: &Step, contract: ContractName) -> bool {
    let document = step.document();
    document.kind == StepKind::State
        && document
            .body
            .as_ref()
            .is_some_and(|body| body.contract == contract.as_str())
}

/// The body of a step holding `tree`, a `contract` of [`BODY_VERSION`] that `reads` accepts
/// once read strictly within `limits`.
///
/// # Errors
///
/// [`Failure::internal`] when `tree` would not read back so: a defect of the caller.
pub(crate) fn state_body(
    tree: Node,
    contract: ContractName,
    limits: ContractLimits,
    reads: impl Fn(&ReadDocument) -> bool,
) -> Result<StepBody, Failure> {
    let read =
        read_strict(&canonical_bytes(&tree), contract, limits).ok_or_else(Failure::internal)?;
    if !reads(&read) {
        return Err(Failure::internal());
    }
    Ok(StepBody {
        contract: contract.as_str().to_owned(),
        contract_version: BODY_VERSION.to_owned(),
        as_read: tree,
    })
}
