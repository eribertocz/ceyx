//! An act on the structure of folders run as one step of the folder tree, recorded first
//! (CON-17.9, CON-17.10, STO-3.13, STO-3.15, CON-15.4).

use std::sync::Arc;

use ceyx_activity_log::record::{Act, ActedOn, Actor, Change, RecordedAct};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{ActivityRecordActedOnKind, ActivityRecordPersonIdentity};
use ceyx_storage::act::{ActOutcome, ActPlan, ActState, StepContent, Tries, run_act};
use ceyx_storage::removal::CondemnedContent;
use ceyx_storage::sequence::{SequenceName, StepWriter};
use ceyx_storage::store::{ObjectStore, StoreFuture};
use ceyx_storage::tree::{ChangedTree, HeldTree, apply_all, write_parts};

use super::check::{ActInput, Checked, check};
use super::id::new_shared_folder_id;
use super::personal::day_of;
use super::read::{FolderReading, read_tree_again};
use super::request::{Requester, TreeRequest};
use super::witness::{ActRecords, MadeOn, Witnesses};
use crate::trash::trash_time;

/// What the acts on folders need of their server.
#[derive(Clone, Copy)]
pub struct FolderActs<'a> {
    /// How folders are read.
    pub reading: FolderReading<'a>,
    /// The writer of steps of the server.
    pub writer: &'a StepWriter<'a>,
    /// Its activity log and feed.
    pub witnesses: Witnesses<'a>,
    /// The condemned content its index holds (STO-9.6).
    pub condemned: &'a dyn CondemnedContent,
    /// The depth of folders, `limits.folder_depth` (CON-17.8).
    pub levels: usize,
    /// How long the trash bin keeps an item, `keep.trash` (CFG-6.2, CON-16.8).
    pub keep_trash: std::time::Duration,
}

/// The plan of one turn of an act, for [`run_act`] on the sequence `folders`.
struct TreePlan<'a> {
    /// What the check needs.
    input: ActInput<'a>,
    /// The tree the act was checked on.
    tree: &'a Arc<HeldTree>,
    /// The act.
    request: &'a TreeRequest,
    /// The depth of folders.
    levels: usize,
    /// The condemned content.
    condemned: &'a dyn CondemnedContent,
    /// The step the act is made on, for its record.
    made_on: &'a MadeOn,
}

impl ActPlan for TreePlan<'_> {
    type Checked = ChangedTree;

    fn read_and_check<'a>(
        &'a self,
        store: &'a dyn ObjectStore,
    ) -> StoreFuture<'a, ActState<ChangedTree>> {
        Box::pin(async move {
            let reading = FolderReading {
                store,
                ..self.input.reading
            };
            let tree = read_tree_again(reading, self.tree).await?;
            let Checked { changes, .. } = check(&self.input, &tree, self.request).await?;
            let changed = apply_all(&tree, changes, self.input.reading.forms, self.levels)?;
            self.made_on.note(tree.state())?;
            Ok(ActState::On {
                after: tree.last().cloned(),
                checked: changed,
            })
        })
    }

    fn write_content<'a>(
        &'a self,
        store: &'a dyn ObjectStore,
        checked: &'a ChangedTree,
    ) -> StoreFuture<'a, StepContent> {
        Box::pin(write_parts(store, checked, self.condemned))
    }
}

/// The act of the activity log `request` is (CON-15.8).
const fn recorded(request: &TreeRequest) -> RecordedAct {
    match request {
        TreeRequest::Create { .. } => RecordedAct::CreateFolder,
        TreeRequest::Rename { .. } => RecordedAct::RenameFolder,
        TreeRequest::Move { .. } => RecordedAct::MoveFolder,
        TreeRequest::Delete { .. } => RecordedAct::DeleteFolder,
        TreeRequest::Recover { .. } => RecordedAct::RecoverFolder,
        TreeRequest::Reassign { .. } => RecordedAct::ReassignPersonalFolder,
    }
}

/// The record of `request` on the folder `id`, by `requester`, changing what `checked` says
/// (CON-15.7, CON-15.16). The version of its object is the step the plan notes in [`MadeOn`].
fn act_of(
    requester: &Requester<'_>,
    request: &TreeRequest,
    id: &Identifier,
    checked: Checked,
) -> Act {
    let person = requester.viewer.asker.person;
    Act {
        act: recorded(request),
        actor: Actor::Person(ActivityRecordPersonIdentity {
            issuer: person.issuer.clone(),
            subject: person.subject.clone(),
        }),
        door: requester.door.clone(),
        object: Some(ActedOn::Item {
            kind: ActivityRecordActedOnKind::Folder,
            id: id.as_str().to_owned(),
            version: None,
        }),
        change: Change {
            before: checked.before,
            after: checked.after,
        },
        request_id: requester.request_id.clone(),
    }
}

/// Runs `request` for `requester` (CON-17.10): checked on the tree read from storage (who may
/// do it, the state `on`, names, depth and cycles), recorded `attempted` and announced, then
/// written as one step of the folder tree, the commit point (STO-3.15). An act that loses the
/// step to another one is checked again on the tree that one left, so two moves that make a
/// cycle only together answer `CYX_LIB_FOLDER_CYCLE`, and is tried again after a random wait that
/// doubles; the acts of this server write their steps one after another (CON-17.9). `delete_folder` sends the
/// folder, every folder under it and what they hold to the trash bin in that one step, and
/// `recover_folder` brings them back in one (CON-17.7, CON-66). It answers the `id` of the
/// folder.
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND`, `CYX_LIB_STATE_CHANGED`, `CYX_LIB_WRONG_STATE`, `CYX_LIB_NOT_ALLOWED`,
/// `CYX_LIB_NAME_TAKEN`, `CYX_LIB_FOLDER_CYCLE`, `CYX_LIB_DEPTH` and `CYX_LIB_TOO_MANY` as the
/// check finds; `CYX_ACT_UNAVAILABLE` when the record cannot be written (CON-15.4);
/// `CYX_STO_UNAVAILABLE`, with nothing done, when the step is lost until the act is tried no more
/// ([`ceyx_storage::act::TRIED_FOR`]); the failures of storage.
pub async fn run_tree_act(
    acts: FolderActs<'_>,
    requester: &Requester<'_>,
    request: &TreeRequest,
) -> Result<Identifier, Failure> {
    let writer = acts.writer;
    let new_id = new_shared_folder_id(writer.clock, writer.randomness)?;
    let now = writer.clock.wall_time();
    let day = day_of(now)?;
    let time = trash_time(now, acts.keep_trash, requester.viewer.owner())?;
    let input = ActInput {
        reading: acts.reading,
        viewer: &requester.viewer,
        new_id: &new_id,
        day: &day,
        time: &time,
    };
    let id = request.folder().cloned().unwrap_or_else(|| new_id.clone());
    let sequence = SequenceName::new("folders")?;
    let mut tries = Tries::new(writer.clock, writer.randomness);
    loop {
        let tree = acts.reading.tree().await?;
        let checked = check(&input, &tree, request).await?;
        let made_on = MadeOn::default();
        let records = ActRecords {
            witnesses: acts.witnesses,
            act: act_of(requester, request, &id, checked),
            made_on: Some(&made_on),
        };
        let plan = TreePlan {
            input: ActInput { ..input },
            tree: &tree,
            request,
            levels: acts.levels,
            condemned: acts.condemned,
            made_on: &made_on,
        };
        let turn = tries.turn(acts.reading.kept.turn()).await?;
        let outcome = run_act(writer, &sequence, &plan, &records).await?;
        drop(turn);
        match outcome {
            ActOutcome::Written(_) => return Ok(id),
            ActOutcome::Taken(_) => tries.wait().await?,
            ActOutcome::Gone => return Err(Failure::new(ErrorCode::LIB_NOT_FOUND)),
        }
    }
}

/// Checks `move_folder` of `folder`, made on `on`, into `parent`, on `tree`, as the act would:
/// who may do it, the state, names, cycles and depth (CON-17.9, CON-17.10). Nothing is written.
///
/// # Errors
///
/// As [`run_tree_act`] before it writes.
pub(super) async fn check_move(
    acts: FolderActs<'_>,
    requester: &Requester<'_>,
    tree: &ceyx_storage::tree::HeldTree,
    folder: &Identifier,
    on: &ceyx_contracts::generated::Identity,
    parent: Option<&Identifier>,
) -> Result<(), Failure> {
    let writer = acts.writer;
    let new_id = new_shared_folder_id(writer.clock, writer.randomness)?;
    let now = writer.clock.wall_time();
    let day = day_of(now)?;
    let time = trash_time(now, acts.keep_trash, requester.viewer.owner())?;
    let input = ActInput {
        reading: acts.reading,
        viewer: &requester.viewer,
        new_id: &new_id,
        day: &day,
        time: &time,
    };
    let request = TreeRequest::Move {
        folder: folder.clone(),
        on: on.clone(),
        parent: parent.cloned(),
    };
    let Checked { changes, .. } = check(&input, tree, &request).await?;
    apply_all(tree, changes, acts.reading.forms, acts.levels).map(|_| ())
}
