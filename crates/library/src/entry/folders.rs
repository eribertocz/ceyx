//! The steps of the folder tree an act on an entry writes besides its own: the person's own
//! personal folder stored before the act places something in it (ROL-10.1), and the day a
//! personal folder was last used after it (CON-49.4).

use std::sync::Arc;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::Date;
use ceyx_storage::feed::{FeedRecord, Outcome};
use ceyx_storage::sequence::{NewStep, SequenceName, StepNumber, WriteOutcome};
use ceyx_storage::tree::{HeldTree, TreeChange, apply_all, last_used, write_parts};

use crate::folder::{FolderActs, read_tree_again};

/// The times a step of the tree lost to another act is made again on the new tree.
const MOST_TURNS: usize = 3;

/// Writes `record` in the feed of the server and waits for it (STO-5.1).
async fn feed(acts: &FolderActs<'_>, record: FeedRecord) -> Result<(), Failure> {
    let mut feed = acts.witnesses.feed.lock().await;
    feed.write(vec![record]).await.failure.map_or(Ok(()), Err)
}

/// Writes the changes `make` makes on the tree read as the next step of `folders`, announced
/// and settled in the feed (STO-5.1), made again on the new tree when another act takes the
/// step first. `make` answers no change when there is none left to make. `tree` is the tree the
/// act read before.
async fn write_tree_step(
    acts: &FolderActs<'_>,
    tree: &Arc<HeldTree>,
    make: impl Fn(&HeldTree) -> Result<Vec<TreeChange>, Failure>,
) -> Result<(), Failure> {
    let sequence = SequenceName::new("folders")?;
    for _ in 0..MOST_TURNS {
        let tree = read_tree_again(acts.reading, tree).await?;
        let changes = make(&tree)?;
        if changes.is_empty() {
            return Ok(());
        }
        let next = apply_all(&tree, changes, acts.reading.forms, acts.levels)?;
        let content = write_parts(acts.writer.store, &next, acts.condemned).await?;
        let number = next
            .after()
            .map_or(Some(StepNumber::FIRST), |last| last.number().next())
            .ok_or_else(Failure::internal)?;
        feed(
            acts,
            FeedRecord::Announcement {
                sequence: sequence.clone(),
                number,
            },
        )
        .await?;
        let step = NewStep {
            holding: content.holding,
            record_id: None,
            claim: None,
        };
        let written = acts.writer.write(&sequence, next.after(), step).await;
        let outcome = match &written {
            Ok(WriteOutcome::Written(_)) => Outcome::Done,
            _ => Outcome::Abandoned,
        };
        feed(
            acts,
            FeedRecord::Done {
                sequence: sequence.clone(),
                number,
                outcome,
            },
        )
        .await?;
        if let WriteOutcome::Written(_) = written? {
            return Ok(());
        }
    }
    Err(Failure::new(ErrorCode::STO_CONFLICT))
}

/// Stores the personal folder `stored` creates, unless the tree holds it by then (ROL-10.1):
/// a step of the tree written before the act's own step.
///
/// # Errors
///
/// `CYX_STO_CONFLICT` when the step is lost three times; the failures of the tree and of the
/// store.
pub(crate) async fn store_personal_folder(
    acts: &FolderActs<'_>,
    tree: &Arc<HeldTree>,
    stored: &TreeChange,
) -> Result<(), Failure> {
    let TreeChange::Create(folder) = stored else {
        return Err(Failure::internal());
    };
    write_tree_step(acts, tree, |tree| {
        Ok(if tree.folder(&folder.id).is_some() {
            Vec::new()
        } else {
            vec![stored.clone()]
        })
    })
    .await
}

/// The personal folder at the root of the folder `id` of `tree`, if any.
fn personal_root(tree: &HeldTree, id: &Identifier) -> Option<Identifier> {
    let mut current = tree.folder(id)?;
    let mut steps = 0;
    while let Some(parent) = &current.parent {
        current = tree.folder(parent)?;
        steps += 1;
        if steps > tree.folders().count() {
            return None;
        }
    }
    matches!(
        current.kind,
        ceyx_storage::tree::FolderKind::Personal { .. }
    )
    .then(|| current.id.clone())
}

/// Records `day` as the day of last use of each personal folder that holds one of `folders`
/// (CON-49.4): one step of the tree after the act's commit point, unless the tree holds that
/// day or a later one. It is not part of the act: when storage fails, it is left, and the next
/// act writes it.
pub(crate) async fn touch_personal_folders(
    acts: &FolderActs<'_>,
    tree: &Arc<HeldTree>,
    folders: &[Identifier],
    day: &Date,
) {
    write_tree_step(acts, tree, |tree| {
        let mut roots: Vec<Identifier> = folders
            .iter()
            .filter_map(|folder| personal_root(tree, folder))
            .collect();
        roots.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        roots.dedup();
        Ok(roots
            .iter()
            .filter_map(|root| last_used(tree, root, day))
            .collect())
    })
    .await
    .ok();
}
