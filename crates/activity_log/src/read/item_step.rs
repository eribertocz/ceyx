//! What a step of an item says of the acts made on it (CON-15.4), and reading it, kept from one
//! page to the next.

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{EndReason, Identity};
use ceyx_storage::removal::end_reason_of;
use ceyx_storage::sequence::{SequenceName, Step, StepNumber, StepRead, end_of, read_step};
use ceyx_storage::store::ObjectStore;
use ceyx_storage::work::wall_time_of;

use super::kept::KeptSteps;
use crate::chain::failures::corrupt;
use crate::chain::records::identity_of_bytes;

/// What a step of an item says of the acts.
#[derive(Clone)]
pub(super) struct ItemStep {
    /// The record it names.
    pub(super) record_id: Option<String>,
    /// The identity of its body (CON-1.5), `None` when it is void (STO-3.11).
    pub(super) body: Option<Identity>,
    /// Whether it is the step `forgotten` of a person.
    pub(super) is_forgotten: bool,
    /// When it was written.
    pub(super) at: WallTime,
}

impl ItemStep {
    /// What `step` says.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when its end or its instant is damaged.
    fn of(step: &Step) -> Result<Self, Failure> {
        let document = step.document();
        let body = document.body.as_ref();
        Ok(Self {
            record_id: document.record_id.clone(),
            body: body
                .map(|body| identity_of_bytes(&canonical_bytes(&body.as_read)))
                .transpose()?,
            is_forgotten: end_reason_of(step)? == Some(EndReason::Forgotten),
            at: wall_time_of(&document.at).ok_or_else(corrupt)?,
        })
    }

    /// Whether it is void: it changes nothing (STO-3.11).
    pub(super) const fn is_void(&self) -> bool {
        self.body.is_none()
    }
}

/// The step `number` of `sequence`, from `kept` or from `store`, or `None` when it is absent.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it is damaged; the failure of the store.
pub(super) async fn item_step(
    store: &dyn ObjectStore,
    kept: &KeptSteps,
    sequence: &SequenceName,
    number: StepNumber,
) -> Result<Option<ItemStep>, Failure> {
    if let Some(step) = kept.item_step(sequence, number)? {
        return Ok(Some(step));
    }
    match read_step(store, sequence, number).await? {
        StepRead::Found(step) => keep(kept, &step).map(Some),
        StepRead::Absent => Ok(None),
    }
}

/// The last step of `sequence` and its number, or `None` when it has none: read forward from the
/// last one kept, when there is one (STO-3.5).
///
/// # Errors
///
/// As [`item_step`].
pub(super) async fn last_item_step(
    store: &dyn ObjectStore,
    kept: &KeptSteps,
    sequence: &SequenceName,
) -> Result<Option<(StepNumber, ItemStep)>, Failure> {
    let Some(mut number) = kept.last_item_step(sequence)? else {
        return end_of(store, sequence)
            .await?
            .map(|step| Ok((step.number(), keep(kept, &step)?)))
            .transpose();
    };
    let mut last = item_step(store, kept, sequence, number).await?;
    while let Some(next) = number.next()
        && let Some(step) = item_step(store, kept, sequence, next).await?
    {
        (number, last) = (next, Some(step));
    }
    Ok(last.map(|step| (number, step)))
}

/// Keeps in `kept` what `step` says, and answers it.
fn keep(kept: &KeptSteps, step: &Step) -> Result<ItemStep, Failure> {
    let said = ItemStep::of(step)?;
    kept.keep_item_step(step.sequence(), step.number(), said.clone())?;
    Ok(said)
}
