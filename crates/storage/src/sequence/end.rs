//! The end and the state of a sequence (STO-3.2, STO-3.5, STO-3.6, STO-3.9).

use ceyx_contracts::error::Failure;

use super::names::{SequenceName, StepNumber};
use super::step::{Step, StepRead, read_step};
use crate::store::{ObjectStore, corrupt};

/// The last step of the sequence of `known`, found by reading the steps after it, one by one,
/// until one is absent (STO-3.5, STO-3.9): `known` itself when the next is absent.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step read is damaged (CON-37.3); otherwise the failure of the store.
pub async fn end_after(store: &dyn ObjectStore, known: Step) -> Result<Step, Failure> {
    let mut last = known;
    while let Some(next) = last.number().next() {
        match read_step(store, last.sequence(), next).await? {
            StepRead::Found(step) => last = step,
            StepRead::Absent => break,
        }
    }
    Ok(last)
}

/// The last step of `sequence` when no step of it is known (STO-3.5), or `None` when it has
/// none. The names under `<sequence>/` are listed once; the highest step number among them is
/// found by sorting, never by the order of the list (STO-3.6); the steps are read forward from
/// it. When that step is absent, the list was not current: the steps are read forward from 1.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step read is damaged (CON-37.3); otherwise the failure of the store.
pub async fn end_of(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
) -> Result<Option<Step>, Failure> {
    let listed = store.list(&sequence.list_prefix()).await?;
    let mut numbers: Vec<StepNumber> = listed
        .iter()
        .filter_map(|name| sequence.step_number_of(name))
        .collect();
    numbers.sort_unstable();
    if let Some(highest) = numbers.last()
        && let StepRead::Found(step) = read_step(store, sequence, *highest).await?
    {
        return end_after(store, step).await.map(Some);
    }
    match read_step(store, sequence, StepNumber::FIRST).await? {
        StepRead::Found(first) => end_after(store, first).await.map(Some),
        StepRead::Absent => Ok(None),
    }
}

/// The state of the sequence whose last step is `end` (STO-3.2): the step with the highest
/// number that is not void, found by reading back from `end` over the void steps; `None` when
/// the steps from 1 are all void, or when there is no step.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step on the way is absent or damaged; otherwise the failure of the
/// store.
pub async fn state_of(store: &dyn ObjectStore, end: Option<Step>) -> Result<Option<Step>, Failure> {
    let Some(mut current) = end else {
        return Ok(None);
    };
    while current.is_void() {
        let Some(previous) = current.number().previous() else {
            return Ok(None);
        };
        current = match read_step(store, current.sequence(), previous).await? {
            StepRead::Found(step) => step,
            StepRead::Absent => return Err(corrupt()),
        };
    }
    Ok(Some(current))
}
