//! A step of a sequence, read and checked (STO-3.7, CON-37.3, CON-37.5, CON-37.6).

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{StepDocument, StepKind};

use super::checked::{MOST_STEP_BYTES, check_step_bytes};
use super::names::{SequenceName, StepNumber};
use crate::store::{ObjectStore, ReadOutcome, corrupt};

/// A step read and checked, or written by this server: a `ceyx.step` whose checksum agrees and
/// whose `sequence` and `number` are those of its object (CON-37.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// The sequence of the step.
    sequence: SequenceName,
    /// The number of the step.
    number: StepNumber,
    /// The document, boxed to keep a step small. Its `body` is not read further: its owner
    /// reads it (CON-37.2).
    document: Box<StepDocument>,
}

impl Step {
    /// The step `number` of `sequence`, holding `document`, already checked.
    pub(super) fn checked(
        sequence: SequenceName,
        number: StepNumber,
        document: StepDocument,
    ) -> Self {
        Self {
            sequence,
            number,
            document: Box::new(document),
        }
    }

    /// The sequence of the step.
    #[must_use]
    pub const fn sequence(&self) -> &SequenceName {
        &self.sequence
    }

    /// The number of the step.
    #[must_use]
    pub const fn number(&self) -> StepNumber {
        self.number
    }

    /// The document of the step (CON-37.2).
    #[must_use]
    pub const fn document(&self) -> &StepDocument {
        &self.document
    }

    /// Whether the step is void (STO-3.11).
    #[must_use]
    pub fn is_void(&self) -> bool {
        self.document.kind == StepKind::Void
    }
}

/// The answer of reading a step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepRead {
    /// The step, checked.
    Found(Step),
    /// No step has the name.
    Absent,
}

/// Reads step `number` of `sequence` (STO-3.7, CON-37.3): at most 5 000 000 bytes from the
/// store, read strictly as a `ceyx.step` of version `1.0.0` with depth 32, then checked.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the step is damaged (CON-37.3, CON-37.6): any finding of strict
/// reading, a checksum that differs, a `sequence` or `number` that is not its name's, or a
/// `body` or `settles` against its `kind`. Otherwise the failure of the store.
pub async fn read_step(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
    number: StepNumber,
) -> Result<StepRead, Failure> {
    let object = sequence.step_object(number)?;
    match store.read(&object, MOST_STEP_BYTES).await? {
        ReadOutcome::Absent => Ok(StepRead::Absent),
        ReadOutcome::Found(bytes) => step_in(&bytes, sequence, number)
            .map(StepRead::Found)
            .ok_or_else(corrupt),
    }
}

/// The step `number` of `sequence` that `bytes` hold, or `None` when they are damaged (CON-37.3).
pub(crate) fn step_in(bytes: &[u8], sequence: &SequenceName, number: StepNumber) -> Option<Step> {
    let document = check_step_bytes(bytes, sequence, number)?;
    Some(Step::checked(sequence.clone(), number, document))
}
