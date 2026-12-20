//! The last step of a forgotten person, `forgotten` (STO-9.4, CON-61).

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::EndReason;

use super::held::HeldPerson;
use super::record::read_person;
use crate::removal::end_body;
use crate::sequence::{NewStep, SequenceName, StepHolding, StepWriter, WriteOutcome};

/// Forgets the person whose sequence is `sequence` (STO-9.4): creates its last step,
/// `forgotten` (CON-61.1), after the end read, so that from that step no server delivers their
/// record. A change that takes the step first is followed by the `forgotten` step on the new
/// state. Ending their sessions and recording the act are the caller's.
///
/// # Errors
///
/// `CYX_PERSON_NOT_FOUND` when the person is already gone (CON-61.3); the failures of
/// [`read_person`] and of [`StepWriter::write`].
pub async fn forget_person(
    writer: &StepWriter<'_>,
    sequence: &SequenceName,
) -> Result<HeldPerson, Failure> {
    loop {
        let held = read_person(writer.store, sequence).await?;
        if held.is_gone() {
            return Err(Failure::new(ErrorCode::PERSON_NOT_FOUND));
        }
        let step = NewStep {
            holding: StepHolding::State(end_body(EndReason::Forgotten)?),
            record_id: None,
            claim: None,
        };
        if let WriteOutcome::Written(step) = writer.write(sequence, held.last(), step).await? {
            return Ok(HeldPerson::gone(step));
        }
    }
}
