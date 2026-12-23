//! The registration of a feed identity in the registry (STO-5.9, STO-2.3, CON-40).

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::StepBody;

use super::body::{read_registry_step, registration_body};
use super::record::Version;
use crate::sequence::{
    NewStep, SequenceName, Step, StepHolding, StepRead, StepWriter, WriteOutcome, end_of, read_step,
};
use crate::store::ObjectStore;

/// The name of the registry (STO-2.3).
const REGISTRY: &str = "registry";

/// Registers the feed identity of `steps`, a server of Ceyx `version` (STO-5.9): one `change`
/// after the last step of the registry, and again after the steps that follow a step another
/// server took.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step of the registry read is damaged or not a registration
/// (CON-40.1); otherwise the failure of the store.
pub(super) async fn register(steps: &StepWriter<'_>, version: &Version) -> Result<(), Failure> {
    let registry = SequenceName::new(REGISTRY)?;
    let mut last = end_of(steps.store, &registry).await?;
    if let Some(step) = &last {
        read_registry_step(step)?;
    }
    loop {
        let body = registration_body(&steps.server, version)?;
        match steps.write(&registry, last.as_ref(), change(body)).await? {
            WriteOutcome::Written(_) => return Ok(()),
            WriteOutcome::Taken(step) => {
                read_registry_step(&step)?;
                last = Some(registry_end(steps.store, step).await?);
            }
        }
    }
}

/// The last step of the registry after `known`, each step read as a registration.
async fn registry_end(store: &dyn ObjectStore, known: Step) -> Result<Step, Failure> {
    let mut last = known;
    while let Some(next) = last.number().next() {
        match read_step(store, last.sequence(), next).await? {
            StepRead::Found(step) => {
                read_registry_step(&step)?;
                last = step;
            }
            StepRead::Absent => break,
        }
    }
    Ok(last)
}

/// A `change` holding `body`, of no act and no claim.
pub(super) const fn change(body: StepBody) -> NewStep {
    NewStep {
        holding: StepHolding::Change(body),
        record_id: None,
        claim: None,
    }
}
