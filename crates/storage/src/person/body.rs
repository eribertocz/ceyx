//! The body of a step of a person's sequence, a `ceyx.person` (CON-19.5), read and written
//! strictly within the size of CON-19.10.

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, ReadDocument,
    canonical_bytes, read_document,
};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{PersonDocument, StepBody, StepKind, read_person, write_person};
use ceyx_text::normalization::is_nfc;

use crate::sequence::Step;
use crate::store::corrupt;

/// The one version of `ceyx.person` this server writes and reads.
const RECORD_VERSION: &str = "1.0.0";

/// The most bytes of a person's record in canonical form (CON-19.10).
const MOST_RECORD_BYTES: u64 = 256 * 1024;

/// The greatest depth of a step (CON-37.6), and so of the record it holds.
const DEEPEST_STEP: u32 = 32;

/// `bytes` read strictly as a `ceyx.person` within the size of a record, or `None`.
fn read_record_bytes(bytes: &[u8]) -> Option<PersonDocument> {
    let versions = [ContractVersion::parse(RECORD_VERSION)?];
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_RECORD_BYTES)?,
        depth: MaxDepth::new(DEEPEST_STEP)?,
    };
    let read: ReadDocument =
        read_document(bytes, ContractName::Person, &versions, limits, &is_nfc).ok()?;
    read_person(&read).ok()
}

/// The record the state step `step` of a person's sequence holds (CON-19.5).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the step is not a `state`, or its body is of another contract, over
/// the size of a record or fails `ceyx.person`.
pub(super) fn record_of(step: &Step) -> Result<PersonDocument, Failure> {
    let document = step.document();
    if document.kind != StepKind::State {
        return Err(corrupt());
    }
    let body = document.body.as_ref().ok_or_else(corrupt)?;
    if body.contract != ContractName::Person.as_str() {
        return Err(corrupt());
    }
    read_record_bytes(&canonical_bytes(&body.as_read)).ok_or_else(corrupt)
}

/// The body of the state step that holds `record` (CON-19.5, CON-19.10).
///
/// # Errors
///
/// `CYX_CON_LIMIT` when the canonical form of `record` is over 256 KiB (CON-19.10);
/// [`Failure::internal`] when it would not read back as a `ceyx.person` of the version this
/// server writes: a defect of the caller. Nothing is written then.
pub(super) fn body_of(record: &PersonDocument) -> Result<StepBody, Failure> {
    let tree = write_person(record);
    let bytes = canonical_bytes(&tree);
    if u64::try_from(bytes.len()).map_or(true, |length| length > MOST_RECORD_BYTES) {
        return Err(Failure::new(ErrorCode::CON_LIMIT));
    }
    read_record_bytes(&bytes).ok_or_else(Failure::internal)?;
    Ok(StepBody {
        contract: ContractName::Person.as_str().to_owned(),
        contract_version: record.contract_version.clone(),
        as_read: tree,
    })
}
