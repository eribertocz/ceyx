//! An act on the structure of folders run as one step of the folder tree, recorded first
//! (CON-17.9, CON-17.10, STO-3.13, STO-3.15, CON-15.4).

use ceyx_activity_log::record::{Act, ActedOn, Actor, Change, RecordedAct};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{ActivityRecordActedOnKind, ActivityRecordPersonIdentity};
use ceyx_storage::act::{ActOutcome, ActPlan, ActState, StepContent, run_act};
use ceyx_storage::removal::{CondemnedContent, remove_sequence};
use ceyx_storage::sequence::{SequenceName, StepWriter};
use ceyx_storage::store::{ObjectStore, StoreFuture};
use ceyx_storage::tree::{ChangedTree, apply_all, read_tree, write_parts};

use super::check::{ActInput, Checked, check};
use super::grants::{StoredGrants, grants_sequence, read_folder_grants};
use super::id::new_shared_folder_id;
use super::personal::day_of;
use super::read::FolderReading;
use super::request::{HeldEntries, Requester, TreeRequest};
use super::witness::{ActRecords, Witnesses};

/// The times an act that lost its step to another act is checked again on the new tree
/// (CON-17.9).
const MOST_TURNS: usize = 3;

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
}

/// How an act on the structure of folders ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeOutcome {
    /// It was done on the folder of this `id`.
    Done(Identifier),
    /// `delete_folder` of a folder that holds folders or entries: nothing was done or
    /// recorded; deleting with content sends it to the trash bin first (CON-17.7), which is not
    /// done here.
    HoldsContent,
}

/// The plan of one turn of an act, for [`run_act`] on the sequence `folders`.
struct TreePlan<'a> {
    /// What the check needs.
    input: ActInput<'a>,
    /// The act.
    request: &'a TreeRequest,
    /// The depth of folders.
    levels: usize,
    /// The condemned content.
    condemned: &'a dyn CondemnedContent,
}

impl ActPlan for TreePlan<'_> {
    type Checked = ChangedTree;

    fn read_and_check<'a>(
        &'a self,
        store: &'a dyn ObjectStore,
    ) -> StoreFuture<'a, ActState<ChangedTree>> {
        Box::pin(async move {
            let tree = read_tree(store, self.input.reading.forms).await?;
            let Checked { changes, .. } = check(&self.input, &tree, self.request).await?;
            let changed = apply_all(&tree, changes, self.input.reading.forms, self.levels)?;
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
        TreeRequest::Reassign { .. } => RecordedAct::ReassignPersonalFolder,
    }
}

/// The record of `request` on the folder `id`, by `requester`, changing what `checked` says
/// (CON-15.7, CON-15.16).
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
            version: request.on().cloned(),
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
/// cycle only together answer `CYX_LIB_FOLDER_CYCLE` (CON-17.9).
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND`, `CYX_LIB_STATE_CHANGED`, `CYX_LIB_NOT_ALLOWED`, `CYX_LIB_NAME_TAKEN`,
/// `CYX_LIB_FOLDER_CYCLE`, `CYX_LIB_DEPTH` and `CYX_LIB_TOO_MANY` as the check finds;
/// `CYX_ACT_UNAVAILABLE` when the record cannot be written (CON-15.4); `CYX_STO_CONFLICT` when
/// the step is lost three times; the failures of storage.
pub async fn run_tree_act(
    acts: FolderActs<'_>,
    requester: &Requester<'_>,
    request: &TreeRequest,
) -> Result<TreeOutcome, Failure> {
    let writer = acts.writer;
    let new_id = new_shared_folder_id(writer.clock, writer.randomness)?;
    let day = day_of(writer.clock.wall_time())?;
    let input = ActInput {
        reading: acts.reading,
        viewer: &requester.viewer,
        new_id: &new_id,
        day: &day,
    };
    let id = request.folder().cloned().unwrap_or_else(|| new_id.clone());
    let sequence = SequenceName::new("folders")?;
    for _ in 0..MOST_TURNS {
        let tree = read_tree(acts.reading.store, acts.reading.forms).await?;
        if holds_content(&tree, request) {
            check(&input, &tree, request).await?;
            return Ok(TreeOutcome::HoldsContent);
        }
        let checked = check(&input, &tree, request).await?;
        let records = ActRecords {
            witnesses: acts.witnesses,
            act: act_of(requester, request, &id, checked),
        };
        let plan = TreePlan {
            input: ActInput { ..input },
            request,
            levels: acts.levels,
            condemned: acts.condemned,
        };
        match run_act(writer, &sequence, &plan, &records).await? {
            ActOutcome::Written(_) => {
                if matches!(request, TreeRequest::Delete { .. }) {
                    end_grants(writer, &id).await?;
                }
                return Ok(TreeOutcome::Done(id));
            }
            ActOutcome::Taken(_) => {}
            ActOutcome::Gone => return Err(Failure::new(ErrorCode::LIB_NOT_FOUND)),
        }
    }
    Err(Failure::new(ErrorCode::STO_CONFLICT))
}

/// Whether `request` deletes a folder that holds a folder of `tree` or an entry.
fn holds_content(tree: &ceyx_storage::tree::HeldTree, request: &TreeRequest) -> bool {
    let TreeRequest::Delete {
        folder, entries, ..
    } = request
    else {
        return false;
    };
    *entries == HeldEntries::Some
        || tree
            .folders()
            .any(|other| other.parent.as_ref() == Some(folder))
}

/// Ends the grants sequence of the deleted folder `id` with `removed`, when it has a step
/// (CON-51.1, CON-61).
///
/// # Errors
///
/// The failures of storage.
async fn end_grants(writer: &StepWriter<'_>, id: &Identifier) -> Result<(), Failure> {
    if let StoredGrants::Open {
        last: Some(last), ..
    } = read_folder_grants(writer.store, id).await?
    {
        remove_sequence(writer, &grants_sequence(id)?, Some(&last)).await?;
    }
    Ok(())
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
    let day = day_of(writer.clock.wall_time())?;
    let input = ActInput {
        reading: acts.reading,
        viewer: &requester.viewer,
        new_id: &new_id,
        day: &day,
    };
    let request = TreeRequest::Move {
        folder: folder.clone(),
        on: on.clone(),
        parent: parent.cloned(),
    };
    let Checked { changes, .. } = check(&input, tree, &request).await?;
    apply_all(tree, changes, acts.reading.forms, acts.levels).map(|_| ())
}
