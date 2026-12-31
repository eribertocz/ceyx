//! Reading a draft again from its steps, keeping it current, and finding a repeated key
//! (STO-3.2, STO-3.9, STO-6.2, STO-6.4, STO-6.5).

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{DashboardDocument, EditDocument};

use super::documents::{read_snapshot, read_version, stored_edit_of};
use super::model::{ApplyEdit, Draft, HeldDraft, KeyFound};
use crate::sequence::{Step, StepNumber, StepRead, end_of, read_step};
use crate::store::{ObjectStore, corrupt};

/// The current draft (STO-6.2): the version of the last snapshot named at or before the last
/// step, followed by the edits of that step and of every later one, applied again in order; the
/// first version when the draft has no step.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step is absent on the way back or does not hold a stored edit, or when a snapshot or the first version is missing or not a dashboard
/// (STO-3.2, STO-3.7); the failure of `apply`; otherwise the failure of the store.
pub async fn read_draft(
    store: &dyn ObjectStore,
    draft: &Draft,
    apply: &dyn ApplyEdit,
) -> Result<HeldDraft, Failure> {
    read_draft_after(store, draft, None, apply).await
}

/// The current draft after a restore (STO-6.2, CON-48.6): the first version of `draft`, which is then
/// the version restored, followed by the edits of the steps after `after`, applied in order. The
/// steps up to it stay as history and are not applied. With no `after`, the draft had no step when
/// it was restored, and every step is applied.
///
/// # Errors
///
/// As [`read_draft`]; `CYX_STO_CORRUPT` when the draft has not the step `after`.
pub async fn read_draft_after(
    store: &dyn ObjectStore,
    draft: &Draft,
    after: Option<StepNumber>,
    apply: &dyn ApplyEdit,
) -> Result<HeldDraft, Failure> {
    let last = end_of(store, &draft.sequence).await?;
    if last.as_ref().map(Step::number) < after {
        return Err(corrupt());
    }
    let version = version_at(store, draft, (after, last.as_ref()), apply).await?;
    Ok(HeldDraft::new(last, version))
}

/// `held` made current (STO-6.5): the step after its last step is read; when absent, `held` is
/// current and is answered unchanged after that one read; otherwise every new step is read, in
/// order, and its edit applied.
///
/// # Errors
///
/// [`Failure::internal`] when `held`'s last step is of another sequence than `draft`;
/// `CYX_STO_CORRUPT` when a new step does not hold a stored edit; the failure of `apply`;
/// otherwise the failure of the store.
pub async fn refresh(
    store: &dyn ObjectStore,
    draft: &Draft,
    held: &HeldDraft,
    apply: &dyn ApplyEdit,
) -> Result<HeldDraft, Failure> {
    let after = known_number(draft, held)?;
    let mut last = held.last().cloned();
    let mut version = held.version().clone();
    for step in steps_after(store, draft, after).await? {
        version = apply.apply(&version, &stored_edit_of(&step)?)?;
        last = Some(step);
    }
    Ok(HeldDraft::new(last, version))
}

/// The first step after `base_step` whose stored edit has `key`, with the version before it and
/// its edit, or `None` when no step to the end has it (STO-6.4, CON-5.15). `base_step` is the
/// step whose version is the `base` of the edit, `None` for the first version. Nothing is
/// written.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when `base_step` or a step before it is absent, or when a step read does
/// not hold a stored edit; the failure of `apply`; otherwise the failure of the store.
pub async fn find_key(
    store: &dyn ObjectStore,
    draft: &Draft,
    base_step: Option<StepNumber>,
    key: &str,
    apply: &dyn ApplyEdit,
) -> Result<Option<KeyFound>, Failure> {
    let mut earlier: Vec<EditDocument> = Vec::new();
    for step in steps_after(store, draft, base_step).await? {
        let edit = stored_edit_of(&step)?;
        if edit.key.as_deref() == Some(key) {
            let base = match base_step {
                None => None,
                Some(number) => Some(found_step(store, draft, number).await?),
            };
            let mut version_before = version_at(store, draft, (None, base.as_ref()), apply).await?;
            for earlier_edit in &earlier {
                version_before = apply.apply(&version_before, earlier_edit)?;
            }
            return Ok(Some(KeyFound {
                step,
                version_before,
                edit,
            }));
        }
        earlier.push(edit);
    }
    Ok(None)
}

/// The number of `held`'s last step, `None` before the first.
///
/// # Errors
///
/// [`Failure::internal`] when that step is of another sequence than `draft`.
fn known_number(draft: &Draft, held: &HeldDraft) -> Result<Option<StepNumber>, Failure> {
    match held.last() {
        None => Ok(None),
        Some(last) if last.sequence() == &draft.sequence => Ok(Some(last.number())),
        Some(_) => Err(Failure::internal()),
    }
}

/// Every step of `draft` after `after` (from step 1 when `None`), read forward one by one until
/// one is absent (STO-3.5, STO-3.9).
async fn steps_after(
    store: &dyn ObjectStore,
    draft: &Draft,
    after: Option<StepNumber>,
) -> Result<Vec<Step>, Failure> {
    let mut steps = Vec::new();
    let mut next = after.map_or(Some(StepNumber::FIRST), StepNumber::next);
    while let Some(number) = next {
        match read_step(store, &draft.sequence, number).await? {
            StepRead::Found(step) => {
                next = number.next();
                steps.push(step);
            }
            StepRead::Absent => break,
        }
    }
    Ok(steps)
}

/// Step `number` of `draft`, which must exist (STO-3.2).
async fn found_step(
    store: &dyn ObjectStore,
    draft: &Draft,
    number: StepNumber,
) -> Result<Step, Failure> {
    match read_step(store, &draft.sequence, number).await? {
        StepRead::Found(step) => Ok(step),
        StepRead::Absent => Err(corrupt()),
    }
}

/// The version of `draft` after `last`, or its first version when `last` is not after `after`
/// (STO-6.2, CON-48.6): read back from `last` to the nearest step that names a snapshot, or to the
/// first one after `after`, then its edit and every later one applied in order.
async fn version_at(
    store: &dyn ObjectStore,
    draft: &Draft,
    (after, last): (Option<StepNumber>, Option<&Step>),
    apply: &dyn ApplyEdit,
) -> Result<DashboardDocument, Failure> {
    let Some(last) = last.filter(|last| Some(last.number()) > after) else {
        return read_version(store, &draft.first_version).await;
    };
    let mut edits = Vec::new();
    let mut current = last.clone();
    let mut version = loop {
        let edit = stored_edit_of(&current)?;
        let snapshot = edit
            .stored
            .as_ref()
            .and_then(|stored| stored.snapshot.clone());
        edits.push(edit);
        if let Some(snapshot) = snapshot {
            break read_snapshot(store, &snapshot).await?;
        }
        let previous = current.number().previous();
        if after.is_some() && previous == after {
            break read_version(store, &draft.first_version).await?;
        }
        let previous = previous.ok_or_else(corrupt)?;
        current = found_step(store, draft, previous).await?;
    };
    for edit in edits.iter().rev() {
        version = apply.apply(&version, edit)?;
    }
    Ok(version)
}
