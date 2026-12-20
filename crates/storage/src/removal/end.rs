//! The last step of a sequence, a `ceyx.end` (CON-61), and a sequence read as open or gone
//! (STO-9.8, STO-9.4, CON-61.3).

use ceyx_contracts::document::ContractName;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    EndContract, EndDocument, EndReason, StepBody, read_end, write_end,
};

use super::strict::{BODY_VERSION, ContractLimits, holds_contract, state_body, state_document};
use crate::sequence::{
    NewStep, SequenceName, Step, StepHolding, StepRead, StepWriter, WriteOutcome, end_after,
    end_of, read_step, state_of,
};
use crate::store::{ObjectStore, corrupt};

/// The limits of a `ceyx.end` (CON-61.3): 1 KB, depth 1.
const END_LIMITS: ContractLimits = ContractLimits {
    bytes: 1_000,
    depth: 1,
};

/// The prefix of the sequences of people (STO-2.3), the only ones `forgotten` ends.
const PEOPLE_PREFIX: &str = "people/";

/// A sequence as a reader finds it (STO-3.2, CON-61.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SequenceState {
    /// The sequence goes on: its last step and its state, `None` for both before its first
    /// step, and a state of `None` when every step is void.
    Open {
        /// The last step, the one a new step follows (STO-3.9).
        last: Option<Step>,
        /// The step with the highest number that is not void (STO-3.2).
        state: Option<Step>,
    },
    /// The sequence ended with a `ceyx.end`: the thing is gone, and an act or a read of it
    /// answers as for something that does not exist (CON-61.3, ERR-1.5).
    Gone {
        /// The last step, the `ceyx.end`.
        last: Step,
        /// Why it ended.
        reason: EndReason,
    },
}

/// The reason of the `ceyx.end` the step `step` holds, or `None` when it holds another body
/// or is not a state (CON-61.1).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when its body is a `ceyx.end` that fails its contract, or `forgotten`
/// outside a sequence of a person (CON-61.1).
pub fn end_reason_of(step: &Step) -> Result<Option<EndReason>, Failure> {
    if !holds_contract(step, ContractName::End) {
        return Ok(None);
    }
    let read = state_document(step, ContractName::End, END_LIMITS)?;
    let reason = read_end(&read).map_err(|_| corrupt())?.reason;
    if reason == EndReason::Forgotten && !step.sequence().as_str().starts_with(PEOPLE_PREFIX) {
        return Err(corrupt());
    }
    Ok(Some(reason))
}

/// The body of the last step that ends a sequence for `reason` (CON-61.2).
///
/// # Errors
///
/// [`Failure::internal`] when the body would not read back, which its form excludes.
pub fn end_body(reason: EndReason) -> Result<StepBody, Failure> {
    let tree = write_end(&EndDocument {
        contract: EndContract::CeyxEnd,
        contract_version: BODY_VERSION.to_owned(),
        reason,
    });
    state_body(tree, ContractName::End, END_LIMITS, |read| {
        read_end(read).is_ok()
    })
}

/// Reads the sequence `sequence`: its end (STO-3.5), then its state (STO-3.2), open or gone.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step read is damaged, a step follows a `ceyx.end`, or a `ceyx.end`
/// is damaged (CON-61.1); otherwise the failure of the store.
pub async fn read_sequence(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
) -> Result<SequenceState, Failure> {
    let last = end_of(store, sequence).await?;
    settle(store, last).await
}

/// Reads the sequence of `known` forward from it (STO-3.5), then its state: open or gone. When
/// `known` is a `ceyx.end`, one read confirms that no step follows it (CON-61.1).
///
/// # Errors
///
/// As [`read_sequence`].
pub async fn read_sequence_after(
    store: &dyn ObjectStore,
    known: Step,
) -> Result<SequenceState, Failure> {
    if let Some(reason) = end_reason_of(&known)? {
        let next = known.number().next().ok_or_else(corrupt)?;
        return match read_step(store, known.sequence(), next).await? {
            StepRead::Found(_) => Err(corrupt()),
            StepRead::Absent => Ok(SequenceState::Gone {
                last: known,
                reason,
            }),
        };
    }
    let last = end_after(store, known).await?;
    settle(store, Some(last)).await
}

/// The state of a sequence whose last step is `last`: gone when it is a `ceyx.end`, open
/// otherwise.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a void step follows a `ceyx.end`, or as [`end_reason_of`].
async fn settle(store: &dyn ObjectStore, last: Option<Step>) -> Result<SequenceState, Failure> {
    if let Some(step) = &last
        && let Some(reason) = end_reason_of(step)?
    {
        return Ok(SequenceState::Gone {
            last: step.clone(),
            reason,
        });
    }
    let state = state_of(store, last.clone()).await?;
    if let Some(step) = &state
        && end_reason_of(step)?.is_some()
    {
        return Err(corrupt());
    }
    Ok(SequenceState::Open { last, state })
}

/// Removes the sequence `sequence` by creating its last step, `removed`, after `last`, the last
/// step its caller read, so that no act can add to it (STO-9.8, CON-61.1). Its other steps are
/// deleted by a later cleaning turn.
///
/// # Errors
///
/// The failures of [`StepWriter::write`].
pub async fn remove_sequence(
    writer: &StepWriter<'_>,
    sequence: &SequenceName,
    last: Option<&Step>,
) -> Result<WriteOutcome, Failure> {
    let step = NewStep {
        holding: StepHolding::State(end_body(EndReason::Removed)?),
        record_id: None,
        claim: None,
    };
    writer.write(sequence, last, step).await
}
