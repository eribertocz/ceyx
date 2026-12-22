//! The steps of the activity log read back strictly (STO-8.6, CON-37.3, CON-41.1): a step that
//! is damaged, or does not hold what its sequence says, is told apart from one that is absent.

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentIdentity, DocumentLimits, MaxDepth, MaxDocumentBytes,
    ReadDocument, canonical_bytes, read_document,
};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordDocument, StepKind, read_activity_group, read_activity_record,
    write_activity_record,
};
use ceyx_crypto::sha256;
use ceyx_storage::sequence::{SequenceName, Step, StepNumber, StepRead, read_step};
use ceyx_storage::store::ObjectStore;
use ceyx_text::normalization::is_nfc;

/// The most canonical bytes of a body of the log: 1 MiB (STO-8.6).
const MOST_BODY_BYTES: u64 = 1_048_576;

/// The greatest depth of a step, and so of its body (CON-37.6).
const DEEPEST_STEP: u32 = 32;

/// The one version of the bodies of the log.
const BODY_VERSION: &str = "1.0.0";

/// What the reading of a step of the log found.
pub(super) enum LogStep<T> {
    /// The step, holding this.
    Found(T),
    /// The step is damaged, or holds something else.
    Damaged,
    /// No step has the name.
    Absent,
}

/// Reads step `number` of `sequence` of `store` and what `held` finds in it.
///
/// # Errors
///
/// The failure of the store, other than a damaged step.
async fn read_with<T>(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
    number: StepNumber,
    held: impl Fn(&Step) -> Option<T>,
) -> Result<LogStep<T>, Failure> {
    match read_step(store, sequence, number).await {
        Ok(StepRead::Found(step)) => Ok(held(&step).map_or(LogStep::Damaged, LogStep::Found)),
        Ok(StepRead::Absent) => Ok(LogStep::Absent),
        Err(failure) if failure == Failure::new(ErrorCode::STO_CORRUPT) => Ok(LogStep::Damaged),
        Err(failure) => Err(failure),
    }
}

/// The records of step `number` of the chain `chain` (CON-41.1).
///
/// # Errors
///
/// The failure of the store, other than a damaged step.
pub(super) async fn read_records(
    store: &dyn ObjectStore,
    chain: &SequenceName,
    number: StepNumber,
) -> Result<LogStep<Vec<ActivityRecordDocument>>, Failure> {
    read_with(store, chain, number, |step| {
        let records = read_activity_group(&body_of(step, ContractName::ActivityGroup)?)
            .ok()?
            .records;
        (!records.is_empty()).then_some(records)
    })
    .await
}

/// The `day_closed` of step `number` of the digests `digests`, with the checksum of the step
/// (STO-8.6).
///
/// # Errors
///
/// The failure of the store, other than a damaged step.
pub(super) async fn read_digest(
    store: &dyn ObjectStore,
    digests: &SequenceName,
    number: StepNumber,
) -> Result<LogStep<(ActivityRecordDocument, String)>, Failure> {
    read_with(store, digests, number, |step| {
        let record = read_activity_record(&body_of(step, ContractName::ActivityRecord)?).ok()?;
        let checksum = step.document().checksum.as_str().to_owned();
        (record.act == ActivityRecordAct::DayClosed).then_some((record, checksum))
    })
    .await
}

/// The body of `step`, a `change`, read strictly as `contract`.
fn body_of(step: &Step, contract: ContractName) -> Option<ReadDocument> {
    let document = step.document();
    if document.kind != StepKind::Change {
        return None;
    }
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_BODY_BYTES)?,
        depth: MaxDepth::new(DEEPEST_STEP)?,
    };
    let bytes = canonical_bytes(&document.body.as_ref()?.as_read);
    let versions = [ContractVersion::parse(BODY_VERSION)?];
    read_document(&bytes, contract, &versions, limits, &is_nfc).ok()
}

/// The identity of `record` as the record after it names it (CON-1.5, STO-8.6).
pub(super) fn identity_text(record: &ActivityRecordDocument) -> String {
    let bytes = canonical_bytes(&write_activity_record(record));
    DocumentIdentity::of(&bytes, &sha256).as_str().to_owned()
}
