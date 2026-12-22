//! A folder past its time in the trash bin leaves the tree at the delete turn, the deepest
//! first, as one step of `folders`, and its grants end with `removed` (STO-9.10 item 1,
//! STO-9.8). Its step is announced in the feed as any act on the tree (STO-3.15); the work
//! of the server makes it, and no person: its `record_id` names no record.

use std::collections::BTreeSet;

use ceyx_clock_and_randomness::new_identifier;
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_storage::act::{ActOutcome, ActWitness, run_act};
use ceyx_storage::feed::{FeedRecord, FeedWriter, Outcome};
use ceyx_storage::removal::{CondemnedContent, SequenceState, read_sequence, remove_sequence};
use ceyx_storage::sequence::{SequenceName, StepPlace, StepWriter};
use ceyx_storage::store::StoreFuture;
use ceyx_storage::tree::{HeldTree, NameForm, TreeAct, TreeChange, read_tree};
use tokio::sync::Mutex;

/// The sequence of the tree of folders (STO-2.3).
const FOLDERS: &str = "folders";

/// The prefix of the sequences of the grants of a folder (STO-2.3).
const GRANTS: &str = "grants/";

/// What leaving the tree needs.
pub(super) struct TreeRemoval<'a, 'f> {
    /// The writer of the server.
    pub(super) writer: &'a StepWriter<'a>,
    /// The feed of the server.
    pub(super) feed: &'a Mutex<FeedWriter<'f>>,
    /// The form of CNV-4.2 of names.
    pub(super) forms: &'a dyn NameForm,
    /// The condemned content the index holds (STO-9.6).
    pub(super) condemned: &'a dyn CondemnedContent,
    /// The depth of folders (CON-17.8).
    pub(super) levels: usize,
}

impl TreeRemoval<'_, '_> {
    /// Removes the folders of `past` the tree still holds, and ends their grants.
    ///
    /// # Errors
    ///
    /// The failures of the tree, of the feed and of [`StepWriter::write`].
    pub(super) async fn remove(&self, past: &BTreeSet<Identifier>) -> Result<usize, Failure> {
        let tree = read_tree(self.writer.store, self.forms).await?;
        let mut held: Vec<&Identifier> =
            past.iter().filter(|id| tree.folder(id).is_some()).collect();
        if held.is_empty() {
            return Ok(0);
        }
        held.sort_by_key(|id| std::cmp::Reverse(depth(&tree, id)));
        let act = TreeAct {
            changes: held
                .iter()
                .map(|id| TreeChange::Delete((*id).clone()))
                .collect(),
            forms: self.forms,
            condemned: self.condemned,
            levels: self.levels,
        };
        let witness = Announced(self);
        let sequence = SequenceName::new(FOLDERS)?;
        if !matches!(
            run_act(self.writer, &sequence, &act, &witness).await?,
            ActOutcome::Written(_)
        ) {
            return Ok(0);
        }
        for id in &held {
            let grants = SequenceName::new(&format!("{GRANTS}{}", id.as_str()))?;
            if let SequenceState::Open {
                last: Some(last), ..
            } = read_sequence(self.writer.store, &grants).await?
            {
                remove_sequence(self.writer, &grants, Some(&last)).await?;
            }
        }
        Ok(held.len())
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

impl Announced<'_, '_, '_> {
    /// Writes `record` in the feed and waits for it.
    async fn feed(&self, record: FeedRecord) -> Result<(), Failure> {
        let mut feed = self.0.feed.lock().await;
        feed.write(vec![record]).await.failure.map_or(Ok(()), Err)
    }
}

impl ActWitness for Announced<'_, '_, '_> {
    fn announce<'a>(&'a self, place: &'a StepPlace) -> StoreFuture<'a, String> {
        Box::pin(async move {
            let writer = self.0.writer;
            let record_id = new_identifier(writer.clock, writer.randomness)?;
            self.feed(FeedRecord::Announcement {
                sequence: place.sequence.clone(),
                number: place.number,
            })
            .await?;
            Ok(record_id.hyphenated().to_string())
        })
    }

    fn done<'a>(&'a self, place: &'a StepPlace, outcome: Outcome) -> StoreFuture<'a, ()> {
        Box::pin(self.feed(FeedRecord::Done {
            sequence: place.sequence.clone(),
            number: place.number,
            outcome,
        }))
    }
}
