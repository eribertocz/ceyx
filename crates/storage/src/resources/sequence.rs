//! Reading the resources sequence of a store, and writing its steps (STO-2.3, CON-47).

use ceyx_contracts::error::Failure;

use super::body::{brand_of, resources_body};
use super::{BrandResources, RESOURCES_SEQUENCE};
use crate::sequence::{
    NewStep, SequenceName, Step, StepHolding, StepWriter, WriteOutcome, end_of, state_of,
};
use crate::store::ObjectStore;

/// What the resources sequence of a store holds: its last step, and the brand its state names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourcesRead {
    /// The last step of the sequence, `None` before its first.
    end: Option<Step>,
    /// The brand the state names, `None` when the sequence has no state.
    brand: Option<BrandResources>,
}

impl ResourcesRead {
    /// The brand the state of the sequence names, `None` when it has no state.
    #[must_use]
    pub const fn brand(&self) -> Option<&BrandResources> {
        self.brand.as_ref()
    }
}

/// The resources sequence.
fn resources_sequence() -> Result<SequenceName, Failure> {
    SequenceName::new(RESOURCES_SEQUENCE)
}

/// The resources sequence of `store` read from `end`, its last step: the state before it over
/// the void steps (STO-3.2) and the brand it names.
async fn read_from(store: &dyn ObjectStore, end: Option<Step>) -> Result<ResourcesRead, Failure> {
    let brand = match state_of(store, end.clone()).await? {
        Some(state) => Some(brand_of(&state)?),
        None => None,
    };
    Ok(ResourcesRead { end, brand })
}

/// Reads the resources sequence of `store` (STO-2.3, CON-47): its end, then its state. It writes
/// nothing.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step read is damaged, or its state is not a `state` holding a
/// `ceyx.resources` (CON-47.1); otherwise the failure of the store.
pub async fn read_resources(store: &dyn ObjectStore) -> Result<ResourcesRead, Failure> {
    read_from(store, end_of(store, &resources_sequence()?).await?).await
}

/// Names `brand` in the resources sequence of the store of `writer`, read as `read` (STO-2.3,
/// CON-47.1): a `state` holding the whole list, after the last step read, created only when the
/// list differs from the state's. When another server created that step first, the sequence is
/// read again from it and the same is done (STO-3.3). The content `brand` names is written
/// before (STO-3.4).
///
/// # Errors
///
/// The errors of [`read_resources`], for the steps another server created; the failures of
/// [`StepWriter::write`]; [`Failure::internal`] when `brand` holds more than four typeface
/// files.
pub async fn write_resources(
    writer: &StepWriter<'_>,
    read: ResourcesRead,
    brand: &BrandResources,
) -> Result<(), Failure> {
    let sequence = resources_sequence()?;
    let mut read = read;
    while read.brand.as_ref() != Some(brand) {
        let step = NewStep {
            holding: StepHolding::State(resources_body(brand)?),
            record_id: None,
            claim: None,
        };
        match writer.write(&sequence, read.end.as_ref(), step).await? {
            WriteOutcome::Written(_) => return Ok(()),
            WriteOutcome::Taken(taken) => read = read_from(writer.store, Some(taken)).await?,
        }
    }
    Ok(())
}
