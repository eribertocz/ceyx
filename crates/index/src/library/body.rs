//! The body of a state step, read strictly as the contract the library expects (CON-37.2,
//! CON-37.3).

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, ReadDocument,
    canonical_bytes, read_document,
};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::StepBody;
use ceyx_text::normalization::is_nfc;

/// The one version of each body this server reads.
pub(crate) const BODY_VERSION: &str = "1.0.0";

/// The most bytes of a step, which holds the body (CON-37.6).
const MOST_STEP_BYTES: u64 = 5_000_000;

/// The greatest depth of a step, which holds the body (CON-37.6).
const MOST_STEP_DEPTH: u32 = 32;

/// `body` read strictly as a `contract` of [`BODY_VERSION`], within the limits of the step
/// that holds it.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the body is of another contract or does not read (CON-37.3).
pub(crate) fn read_body(body: &StepBody, contract: ContractName) -> Result<ReadDocument, Failure> {
    if body.contract != contract.as_str() {
        return Err(corrupt());
    }
    read_strict(
        &canonical_bytes(&body.as_read),
        contract,
        MOST_STEP_BYTES,
        MOST_STEP_DEPTH,
    )
}

/// `bytes` read strictly as a `contract` of [`BODY_VERSION`] of at most `bytes_at_most` bytes
/// and depth `depth`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when they do not read so (CON-37.3).
pub(crate) fn read_strict(
    bytes: &[u8],
    contract: ContractName,
    bytes_at_most: u64,
    depth: u32,
) -> Result<ReadDocument, Failure> {
    let versions = [ContractVersion::parse(BODY_VERSION).ok_or_else(Failure::internal)?];
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(bytes_at_most).ok_or_else(Failure::internal)?,
        depth: MaxDepth::new(depth).ok_or_else(Failure::internal)?,
    };
    read_document(bytes, contract, &versions, limits, &is_nfc).map_err(|_| corrupt())
}

/// `CYX_STO_CORRUPT`: a stored object is damaged.
pub(crate) fn corrupt() -> Failure {
    Failure::new(ErrorCode::STO_CORRUPT)
}
