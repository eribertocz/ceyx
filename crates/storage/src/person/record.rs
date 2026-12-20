//! Reading a person's record and changing it on the state read (CON-19.9, CON-19.10).

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::PersonDocument;

use super::body::{body_of, record_of};
use super::held::HeldPerson;
use super::limits::check_counts;
use crate::removal::{SequenceState, end_reason_of, read_sequence};
use crate::sequence::{NewStep, SequenceName, StepHolding, StepWriter, WriteOutcome};
use crate::store::ObjectStore;

/// Reads the record of the person whose sequence is `sequence`: its end, then its state
/// (CON-19.9). A sequence that ended with `forgotten` is a person gone (CON-61.3). It writes
/// nothing.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step read is damaged, or its state is not a `state` holding a
/// `ceyx.person` within the size of a record (CON-19.10) or a `ceyx.end` (CON-61.1); otherwise
/// the failure of the store.
pub async fn read_person(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
) -> Result<HeldPerson, Failure> {
    match read_sequence(store, sequence).await? {
        SequenceState::Gone { last, .. } => Ok(HeldPerson::gone(last)),
        SequenceState::Open { last, state } => {
            let record = state.as_ref().map(record_of).transpose()?;
            Ok(HeldPerson::new(last, record))
        }
    }
}

/// Writes `record` as the record of the person whose sequence is `sequence`, made on `on`, the
/// state its caller read (CON-19.9): a `state` step after `on`'s last step, with no
/// `record_id`, since a person's own record is changed without an activity record. The counts
/// are checked first, then the size (CON-19.10); nothing is written when either refuses.
///
/// # Errors
///
/// `CYX_PERSON_TOO_MANY` and [`Failure::internal`] as [`check_counts`] answers them;
/// `CYX_CON_LIMIT` when the record is over 256 KiB (CON-19.10); `CYX_PERSON_STATE_CHANGED` when
/// another change took the step after `on` (CON-19.9); `CYX_PERSON_NOT_FOUND` when the person
/// is gone, in `on` or in the step that took the one after it (CON-61.3); nothing is written
/// then. [`Failure::internal`] when `on` is of
/// another sequence or the record would not read back; otherwise the failures of
/// [`StepWriter::write`].
pub async fn change_person(
    writer: &StepWriter<'_>,
    sequence: &SequenceName,
    on: &HeldPerson,
    record: &PersonDocument,
) -> Result<HeldPerson, Failure> {
    if on.is_gone() {
        return Err(Failure::new(ErrorCode::PERSON_NOT_FOUND));
    }
    check_counts(record)?;
    let step = NewStep {
        holding: StepHolding::State(body_of(record)?),
        record_id: None,
        claim: None,
    };
    match writer.write(sequence, on.last(), step).await? {
        WriteOutcome::Written(step) => Ok(HeldPerson::new(Some(step), Some(record.clone()))),
        WriteOutcome::Taken(step) if end_reason_of(&step)?.is_some() => {
            Err(Failure::new(ErrorCode::PERSON_NOT_FOUND))
        }
        WriteOutcome::Taken(_) => Err(Failure::new(ErrorCode::PERSON_STATE_CHANGED)),
    }
}
