//! A work sequence read, and its next step taken (STO-7.4, CON-53.1).

use ceyx_contracts::error::Failure;

use super::Work;
use super::body::{WorkStep, work_body, work_step_of};
use crate::sequence::{NewStep, Step, StepHolding, StepWriter, WriteOutcome, end_of, state_of};
use crate::store::ObjectStore;

/// A work sequence as a server read it: its last step and what that step says, `None` for both
/// before the first step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldWork {
    /// The work.
    work: Work,
    /// The last step, the one the next step follows (STO-3.9).
    last: Option<Step>,
    /// The state step and what it says.
    state: Option<(Step, WorkStep)>,
}

impl HeldWork {
    /// The work.
    #[must_use]
    pub const fn work(&self) -> Work {
        self.work
    }

    /// The last step, `None` before the first.
    #[must_use]
    pub const fn last(&self) -> Option<&Step> {
        self.last.as_ref()
    }

    /// The state step and what it says, `None` before the first.
    #[must_use]
    pub fn state(&self) -> Option<(&Step, &WorkStep)> {
        self.state.as_ref().map(|(step, said)| (step, said))
    }
}

/// Reads the sequence of `work`: its end, then its state (STO-3.5, STO-3.2).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step read is damaged or does not hold a `ceyx.work_step` of `work`
/// (CON-53.1); otherwise the failure of the store.
pub async fn read_work(store: &dyn ObjectStore, work: Work) -> Result<HeldWork, Failure> {
    let last = end_of(store, &work.sequence()?).await?;
    let state = match state_of(store, last.clone()).await? {
        Some(step) => {
            let said = work_step_of(&step, work)?;
            Some((step, said))
        }
        None => None,
    };
    Ok(HeldWork { work, last, state })
}

/// Takes the turn of the work of `held` by creating the next step of its sequence, `step`,
/// after the last step read (STO-7.4). The answer is the step written when this server took
/// it, and `None` when another server created that step first: it does the work, or has done
/// it. No lock is held and nothing is released; the notice of the step is the caller's.
///
/// # Errors
///
/// [`Failure::internal`] when `step` is of another work; otherwise the failures of
/// [`StepWriter::write`].
pub async fn take_work(
    writer: &StepWriter<'_>,
    held: &HeldWork,
    step: &WorkStep,
) -> Result<Option<Step>, Failure> {
    if step.work() != held.work {
        return Err(Failure::internal());
    }
    let new = NewStep {
        holding: StepHolding::State(work_body(step)?),
        record_id: None,
        claim: None,
    };
    match writer
        .write(&held.work.sequence()?, held.last.as_ref(), new)
        .await?
    {
        WriteOutcome::Written(step) => Ok(Some(step)),
        WriteOutcome::Taken(_) => Ok(None),
    }
}

/// The state steps of `held` read back from its state, the state first, until `until` says
/// one is the last needed or the sequence begins.
///
/// # Errors
///
/// As [`read_work`].
pub(super) async fn back_until(
    store: &dyn ObjectStore,
    held: &HeldWork,
    until: impl Fn(&WorkStep) -> bool,
) -> Result<Option<(Step, WorkStep)>, Failure> {
    let mut current = held.state.clone();
    while let Some((step, said)) = current {
        if until(&said) {
            return Ok(Some((step, said)));
        }
        let Some(previous) = step.number().previous() else {
            return Ok(None);
        };
        let earlier = crate::sequence::read_step(store, step.sequence(), previous).await?;
        current = match earlier {
            crate::sequence::StepRead::Found(found) => match state_of(store, Some(found)).await? {
                Some(found) => {
                    let said = work_step_of(&found, held.work)?;
                    Some((found, said))
                }
                None => None,
            },
            crate::sequence::StepRead::Absent => return Err(crate::store::corrupt()),
        };
    }
    Ok(None)
}
