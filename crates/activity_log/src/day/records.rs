//! A step of the digests read back: one `ceyx.activity_record`, read strictly (STO-8.6).

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, canonical_bytes,
    read_document,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordDocument, StepKind, read_activity_record,
};
use ceyx_storage::sequence::Step;
use ceyx_text::normalization::is_nfc;

use crate::chain::failures::corrupt;

/// The most canonical bytes of a digest read: 1 MiB, the size of a step of a chain.
const MOST_DIGEST_BYTES: u64 = 1_048_576;

/// The greatest depth of a step, and so of its body (CON-37.6).
const DEEPEST_STEP: u32 = 32;

/// The one version of `ceyx.activity_record` read.
const RECORD_VERSION: &str = "1.0.0";

/// The `day_closed` record of the digests step `step`, read strictly.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the step is not a `change` whose body is one `day_closed`.
pub(crate) fn record_of_step(step: &Step) -> Result<ActivityRecordDocument, Failure> {
    let document = step.document();
    if document.kind != StepKind::Change {
        return Err(corrupt());
    }
    let body = document.body.as_ref().ok_or_else(corrupt)?;
    let record = record_from_bytes(&canonical_bytes(&body.as_read)).ok_or_else(corrupt)?;
    if record.act != ActivityRecordAct::DayClosed {
        return Err(corrupt());
    }
    Ok(record)
}

/// The record `bytes` hold, read strictly as a `ceyx.activity_record` of version `1.0.0`, or
/// `None`.
fn record_from_bytes(bytes: &[u8]) -> Option<ActivityRecordDocument> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_DIGEST_BYTES)?,
        depth: MaxDepth::new(DEEPEST_STEP)?,
    };
    let versions = [ContractVersion::parse(RECORD_VERSION)?];
    let read = read_document(
        bytes,
        ContractName::ActivityRecord,
        &versions,
        limits,
        &is_nfc,
    )
    .ok()?;
    read_activity_record(&read).ok()
}
