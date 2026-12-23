//! A folder past its time in the trash bin leaves the tree at the delete turn, the deepest
//! first, as one step of `folders`, and its grants end with `removed` (STO-9.10 item 1,
//! STO-9.8). Its step is announced in the feed as any act on the tree (STO-3.15); the work
//! of the server makes it, and no person: its `record_id` names no record.

use std::collections::BTreeSet;

use ceyx_clock_and_randomness::{WallTime, new_identifier};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_storage::act::{ActOutcome, ActPlan, ActState, ActWitness, StepContent, run_act};
use ceyx_storage::feed::{FeedRecord, Outcome};
use ceyx_storage::removal::{CondemnedContent, SequenceState, read_sequence};
use ceyx_storage::sequence::{SequenceName, Step, StepNumber, StepPlace};
use ceyx_storage::store::{ObjectStore, StoreFuture};
use ceyx_storage::tree::{ChangedTree, HeldTree, NameForm, TreeAct, TreeChange, read_tree};

use super::ending::Ending;
use super::kinds::older_than;

/// The sequence of the tree of folders (STO-2.3).
const FOLDERS: &str = "folders";

/// The prefix of the sequences of the grants of a folder (STO-2.3).
const GRANTS: &str = "grants/";

/// What leaving the tree needs.
pub(super) struct TreeRemoval<'a, 'f> {
    /// The writer and the feed of the server.
    pub(super) ending: Ending<'a, 'f>,
    /// The form of CNV-4.2 of names.
    pub(super) forms: &'a dyn NameForm,
    /// The condemned content the index holds (STO-9.6).
    pub(super) condemned: &'a dyn CondemnedContent,
    /// The depth of folders (CON-17.8).
    pub(super) levels: usize,
}

impl TreeRemoval<'_, '_> {
    /// Removes the folders of `past` still past their time at `now` in the tree, and ends their
    /// grants. What was recovered meanwhile stays; a folder recovered just before the step of the
    /// tree leaves every one to the next turn.
    ///
    /// # Errors
    ///
    /// The failures of the tree, of the feed and of the writer of steps.
    pub(super) async fn remove(
        &self,
        past: &BTreeSet<Identifier>,
        now: WallTime,
    ) -> Result<usize, Failure> {
        let tree = read_tree(self.ending.writer.store, self.forms).await?;
        let mut held: Vec<&Identifier> = past.iter().filter(|id| is_past(&tree, id, now)).collect();
        if held.is_empty() {
            return Ok(0);
        }
        held.sort_by_key(|id| std::cmp::Reverse(depth(&tree, id)));
        let tree_act = TreeAct {
            changes: held
                .iter()
                .map(|id| TreeChange::Delete((*id).clone()))
                .collect(),
            forms: self.forms,
            condemned: self.condemned,
            levels: self.levels,
        };
        let act = StillPast {
            tree_act,
            on: tree.last().map(Step::number),
        };
        let witness = Announced(self);
        let sequence = SequenceName::new(FOLDERS)?;
        match run_act(self.ending.writer, &sequence, &act, &witness).await {
            Ok(ActOutcome::Written(_)) => {}
            Ok(_) => return Ok(0),
            Err(failure) if failure == tree_changed() => return Ok(0),
            Err(failure) => return Err(failure),
        }
        for id in &held {
            let grants = SequenceName::new(&format!("{GRANTS}{}", id.as_str()))?;
            if let SequenceState::Open {
                last: Some(last), ..
            } = read_sequence(self.ending.writer.store, &grants).await?
            {
                self.ending.end(&last).await?;
            }
        }
        Ok(held.len())
    }
}

/// Whether the folder `id` of `tree` is in the trash bin past its time at `now`.
fn is_past(tree: &HeldTree, id: &Identifier, now: WallTime) -> bool {
    tree.folder(id)
        .and_then(|folder| folder.trash.as_ref())
        .is_some_and(|trash| older_than(&trash.until, now, std::time::Duration::ZERO))
}

/// The failure of a removal whose tree another act changed since it was read.
const fn tree_changed() -> Failure {
    Failure::new(ErrorCode::LIB_STATE_CHANGED)
}

/// The removal of the folders found past their time on one step of the tree, made on that step
/// or not at all: another step may have recovered one of them.
struct StillPast<'a> {
    /// The removal.
    tree_act: TreeAct<'a>,
    /// The step of the tree the folders were found on.
    on: Option<StepNumber>,
}

impl ActPlan for StillPast<'_> {
    type Checked = ChangedTree;

    fn read_and_check<'a>(
        &'a self,
        store: &'a dyn ObjectStore,
    ) -> StoreFuture<'a, ActState<ChangedTree>> {
        Box::pin(async move {
            let state = self.tree_act.read_and_check(store).await?;
            match &state {
                ActState::On { after, .. } if after.as_ref().map(Step::number) != self.on => {
                    Err(tree_changed())
                }
                _ => Ok(state),
            }
        })
    }

    fn write_content<'a>(
        &'a self,
        store: &'a dyn ObjectStore,
        checked: &'a ChangedTree,
    ) -> StoreFuture<'a, StepContent> {
        self.tree_act.write_content(store, checked)
    }
}

/// The depth of the folder `id` in `tree`: 1 at the top.
fn depth(tree: &HeldTree, id: &Identifier) -> usize {
    let mut depth = 0;
    let mut current = tree.folder(id);
    while let Some(folder) = current {
        depth += 1;
        current = folder
            .parent
            .as_ref()
            .and_then(|parent| tree.folder(parent));
        if depth > tree.folders().count() {
            break;
        }
    }
    depth
}

/// The witness of the step of the tree: its announcement and "done" in the feed.
struct Announced<'r, 'a, 'f>(&'r TreeRemoval<'a, 'f>);

impl ActWitness for Announced<'_, '_, '_> {
    fn announce<'a>(&'a self, place: &'a StepPlace) -> StoreFuture<'a, String> {
        Box::pin(async move {
            let writer = self.0.ending.writer;
            let record_id = new_identifier(writer.clock, writer.randomness)?;
            self.0
                .ending
                .tell(FeedRecord::Announcement {
                    sequence: place.sequence.clone(),
                    number: place.number,
                })
                .await?;
            Ok(record_id.hyphenated().to_string())
        })
    }

    fn done<'a>(&'a self, place: &'a StepPlace, outcome: Outcome) -> StoreFuture<'a, ()> {
        Box::pin(self.0.ending.tell(FeedRecord::Done {
            sequence: place.sequence.clone(),
            number: place.number,
            outcome,
        }))
    }
}
