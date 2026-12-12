//! Reading the layout sequence of a store, and creating its first step (STO-11.15).

use ceyx_contracts::error::Failure;

use super::body::{first_layout_body, layout_of};
use super::{KnownLayout, LAYOUT_SEQUENCE, LayoutRead};
use crate::sequence::{
    NewStep, SequenceName, Step, StepHolding, StepWriter, WriteOutcome, end_of, state_of,
};
use crate::store::ObjectStore;

/// The layout sequence.
fn layout_sequence() -> Result<SequenceName, Failure> {
    SequenceName::new(LAYOUT_SEQUENCE)
}

/// The last step of the layout sequence of `store` and its state (STO-3.2, STO-3.5).
async fn end_and_state(store: &dyn ObjectStore) -> Result<(Option<Step>, Option<Step>), Failure> {
    let end = end_of(store, &layout_sequence()?).await?;
    let state = state_of(store, end.clone()).await?;
    Ok((end, state))
}

/// Reads the layout sequence of `store` (STO-11.2, STO-11.15): its end, then its state. It
/// writes nothing.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step read is damaged, or its state is not a `state` holding a
/// `ceyx.layout` (CON-42.1); `CYX_STO_LAYOUT_NEWER` when the state names a layout other than 1
/// (STO-11.2); otherwise the failure of the store.
pub async fn read_layout_sequence(store: &dyn ObjectStore) -> Result<LayoutRead, Failure> {
    match end_and_state(store).await? {
        (_, Some(state)) => layout_of(&state).map(LayoutRead::Known),
        (_, None) => Ok(LayoutRead::NoStep),
    }
}

/// Makes sure the layout sequence of the store of `writer` has a state (STO-11.15): with a
/// state, reads it as [`read_layout_sequence`] does; with none, writes step 1, a `state` holding
/// layout 1, with no record and no claim. When another server created that step first, the
/// step it created is read the same way (STO-3.3).
///
/// # Errors
///
/// The errors of [`read_layout_sequence`], for the state read or the step another server
/// created; the failures of [`StepWriter::write`].
pub async fn ensure_layout(writer: &StepWriter<'_>) -> Result<KnownLayout, Failure> {
    let (end, state) = end_and_state(writer.store).await?;
    if let Some(state) = state {
        return layout_of(&state);
    }
    let step = NewStep {
        holding: StepHolding::State(first_layout_body()?),
        record_id: None,
        claim: None,
    };
    match writer
        .write(&layout_sequence()?, end.as_ref(), step)
        .await?
    {
        WriteOutcome::Written(_) => Ok(KnownLayout::One),
        WriteOutcome::Taken(step) => layout_of(&step),
    }
}
