//! The last step of a forgotten person, `forgotten` (STO-9.4, CON-61), and their personal
//! folder sent to the trash bin when it was not reassigned (ROL-10.6).

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::EndReason;

use super::held::HeldPerson;
use super::record::read_person;
use crate::act::{ActOutcome, ActWitness, run_act};
use crate::removal::{CondemnedContent, end_body};
use crate::sequence::{NewStep, SequenceName, StepHolding, StepWriter, WriteOutcome};
use crate::tree::{
    FolderKind, FolderOwner, NameForm, TrashTime, TreeAct, read_tree, trash_changes,
};

/// The times the act on the folder tree is checked again on the tree another act left
/// (CON-17.9).
const MOST_TURNS: usize = 3;

/// What sending the personal folder of a forgotten person to the trash bin needs.
#[derive(Clone, Copy)]
pub struct ForgottenFolder<'a> {
    /// The form of CNV-4.2 of names, the caller's.
    pub forms: &'a dyn NameForm,
    /// The condemned content the writer's index holds (STO-9.6).
    pub condemned: &'a dyn CondemnedContent,
    /// The depth of folders, a [Default] of the caller (CON-17.8).
    pub levels: usize,
    /// When it goes to the trash bin and when it is removed (CON-66.1).
    pub time: &'a TrashTime,
}

/// Forgets the person whose sequence is `sequence` (STO-9.4): creates its last step,
/// `forgotten` (CON-61.1), after the end read, so that from that step no server delivers their
/// record. A change that takes the step first is followed by the `forgotten` step on the new
/// state. Ending their sessions and recording the act are the caller's.
///
/// # Errors
///
/// `CYX_PERSON_NOT_FOUND` when the person is already gone (CON-61.3); the failures of
/// [`read_person`] and of [`StepWriter::write`].
pub async fn forget_person(
    writer: &StepWriter<'_>,
    sequence: &SequenceName,
) -> Result<HeldPerson, Failure> {
    loop {
        let held = read_person(writer.store, sequence).await?;
        if held.is_gone() {
            return Err(Failure::new(ErrorCode::PERSON_NOT_FOUND));
        }
        let step = NewStep {
            holding: StepHolding::State(end_body(EndReason::Forgotten)?),
            record_id: None,
            claim: None,
        };
        if let WriteOutcome::Written(step) = writer.write(sequence, held.last(), step).await? {
            return Ok(HeldPerson::gone(step));
        }
    }
}

/// Sends the personal folder of `owner`, when the tree holds one out of the trash bin, to the
/// trash bin with everything it holds, as one act recorded through `witness` and written as one
/// step of `folders` (ROL-10.6, CON-17.7, CON-66.1). A folder reassigned before is shared and is
/// not touched (ROL-10.5). An act that loses the step is checked again on the new tree. It
/// answers the `id` of the folder sent, or `None` when there was none.
///
/// # Errors
///
/// `CYX_STO_CONFLICT` when the step is lost three times; the failures of the tree, of
/// `witness` and of [`run_act`].
pub async fn trash_personal_folder(
    writer: &StepWriter<'_>,
    owner: &FolderOwner,
    folder: ForgottenFolder<'_>,
    witness: &dyn ActWitness,
) -> Result<Option<Identifier>, Failure> {
    let sequence = SequenceName::new("folders")?;
    for _ in 0..MOST_TURNS {
        let tree = read_tree(writer.store, folder.forms).await?;
        let Some(personal) = tree.folders().find(|held| {
            !held.in_trash()
                && matches!(&held.kind, FolderKind::Personal { owner: of, .. } if of == owner)
        }) else {
            return Ok(None);
        };
        let id = personal.id.clone();
        let act = TreeAct {
            changes: trash_changes(&tree, &id, folder.time)?,
            forms: folder.forms,
            condemned: folder.condemned,
            levels: folder.levels,
        };
        match run_act(writer, &sequence, &act, witness).await? {
            ActOutcome::Written(_) => return Ok(Some(id)),
            ActOutcome::Taken(_) => {}
            ActOutcome::Gone => return Err(Failure::internal()),
        }
    }
    Err(Failure::new(ErrorCode::STO_CONFLICT))
}
