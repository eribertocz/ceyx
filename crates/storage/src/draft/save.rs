//! Saving an applied edit as the next step of a draft (STO-3.3, STO-3.4, STO-6.1, STO-6.6,
//! CON-5.22).

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{EditDocument, EditStored, EditStoredDoor};

use super::documents::{snapshot_of, step_body_of, stored_edit_of, version_bytes};
use super::model::{Author, Draft, HeldDraft, SaveOutcome};
use crate::sequence::{NewStep, StepHolding, StepWriter, WriteOutcome, write_content};

/// The edits between two snapshots of a draft [Default] (STO-6.1).
const EDITS_PER_SNAPSHOT: u64 = 50;

/// Saves `edit`, the edit its caller has just applied on the version of `held`, as the step
/// after `held`'s last step of `draft` (STO-6.1, CON-5.22).
///
/// The step stores `edit` without `mode` and with `stored`: the person, the door and the client
/// of `author`, `restore_point_before` when it is true, and `snapshot` when the step is 1, 51,
/// 101 and so on, when the edit of the step before has `restore_point`, or when
/// `restore_point_before` is true. With a snapshot, the canonical bytes of `held`'s version are
/// written first as content of `snapshot_generation` (STO-3.4).
///
/// Saving costs one "create" of a step, plus one of content with a snapshot; it is never
/// announced and writes no activity record (STO-6.6).
///
/// # Errors
///
/// [`Failure::internal`] when `author` has a client with the door `browser`, or none with
/// another door, when `held`'s last step is of another sequence, or when the stored edit would
/// not read back: defects of the caller. `CYX_STO_CORRUPT` when `held`'s last step does not
/// hold a stored edit. Otherwise the failure of writing the content or the step.
pub async fn save_edit(
    writer: &StepWriter<'_>,
    draft: &Draft,
    held: &HeldDraft,
    edit: &EditDocument,
    author: &Author,
    restore_point_before: bool,
    snapshot_generation: u32,
) -> Result<SaveOutcome, Failure> {
    let client_expected = author.door != EditStoredDoor::Browser;
    if author.client.is_some() != client_expected {
        return Err(Failure::internal());
    }
    let with_snapshot = restore_point_before || snapshot_due(draft, held)?;
    let snapshot = if with_snapshot {
        let bytes = version_bytes(held.version());
        let content = write_content(writer.store, bytes, snapshot_generation).await?;
        Some(snapshot_of(&content)?)
    } else {
        None
    };
    let stored = EditDocument {
        mode: None,
        stored: Some(EditStored {
            client: author.client.clone(),
            door: author.door,
            person: author.person.clone(),
            restore_point_before: restore_point_before.then_some(true),
            snapshot,
        }),
        ..edit.clone()
    };
    let step = NewStep {
        holding: StepHolding::Change(step_body_of(&stored)?),
        record_id: None,
        claim: None,
    };
    match writer.write(&draft.sequence, held.last(), step).await? {
        WriteOutcome::Written(step) => Ok(SaveOutcome::Saved(step)),
        WriteOutcome::Taken(_) => Ok(SaveOutcome::Taken),
    }
}

/// Whether the step after `held`'s last step stores the version before it (STO-6.1): its
/// number is 1, 51, 101 and so on, or the edit of the step before has `restore_point`.
///
/// # Errors
///
/// [`Failure::internal`] when `held`'s last step is of another sequence than `draft`;
/// `CYX_STO_CORRUPT` when it does not hold a stored edit.
fn snapshot_due(draft: &Draft, held: &HeldDraft) -> Result<bool, Failure> {
    let Some(last) = held.last() else {
        return Ok(true);
    };
    if last.sequence() != &draft.sequence {
        return Err(Failure::internal());
    }
    let next = last.number().get() + 1;
    if next % EDITS_PER_SNAPSHOT == 1 {
        return Ok(true);
    }
    Ok(stored_edit_of(last)?.restore_point.is_some())
}
