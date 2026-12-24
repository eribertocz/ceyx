//! The steps of the folder tree an act on an entry writes besides its own: the person's own
//! personal folder stored before the act places something in it (ROL-10.1), and the day a
//! personal folder was last used after it (CON-49.4).

use std::sync::Arc;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Date;
use ceyx_storage::act::Tries;
use ceyx_storage::feed::{FeedRecord, Outcome};
use ceyx_storage::sequence::{NewStep, SequenceName, StepNumber, WriteOutcome};
use ceyx_storage::tree::{HeldTree, TreeChange, apply_all, last_used, write_parts};

use crate::folder::{FolderActs, read_tree_again};

/// The times the day of last use is written again when its step is lost: the next act writes it
/// otherwise (CON-49.4).
const MOST_LOST: usize = 3;

/// Writes `record` in the feed of the server and waits for it (STO-5.1).
async fn feed(acts: &FolderActs<'_>, record: FeedRecord) -> Result<(), Failure> {
    let mut feed = acts.witnesses.feed.lock().await;
    feed.write(vec![record]).await.failure.map_or(Ok(()), Err)
}

/// Writes the changes `make` makes on the tree read as the next step of `folders`, announced
/// and settled in the feed (STO-5.1), in the turn of an act that has begun as `tries` says.
/// `make` answers no change when there is none left to make. `tree` is the tree the act read
/// before. Answers whether nothing is left to write: not when another act took the step first.
async fn write_tree_step(
    acts: &FolderActs<'_>,
    tries: &Tries<'_>,
    tree: &Arc<HeldTree>,
    make: &(impl Fn(&HeldTree) -> Result<Vec<TreeChange>, Failure> + Sync),
) -> Result<bool, Failure> {
    let sequence = SequenceName::new("folders")?;
    let _turn = tries.turn(acts.reading.kept.turn()).await?;
    let tree = read_tree_again(acts.reading, tree).await?;
    let changes = make(&tree)?;
    if changes.is_empty() {
        return Ok(true);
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
    Ok(matches!(written?, WriteOutcome::Written(_)))
}

/// Stores the personal folder `stored` creates, unless the tree holds it by then (ROL-10.1):
/// a step of the tree written before the act's own step, tried again when another act takes it
/// (CON-17.9).
///
/// # Errors
///
/// `CYX_STO_UNAVAILABLE` when the step is lost until the act is tried no more; the failures of the
/// tree and of the store.
pub(crate) async fn store_personal_folder(
    acts: &FolderActs<'_>,
    tree: &Arc<HeldTree>,
    stored: &TreeChange,
) -> Result<(), Failure> {
    let TreeChange::Create(folder) = stored else {
        return Err(Failure::internal());
    };
    let make = |tree: &HeldTree| {
        Ok(if tree.folder(&folder.id).is_some() {
            Vec::new()
        } else {
            vec![stored.clone()]
        })
    };
    let mut tries = Tries::new(acts.writer.clock, acts.writer.randomness);
    while !write_tree_step(acts, &tries, tree, &make).await? {
        tries.wait().await?;
    }
    Ok(())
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
    let make = |tree: &HeldTree| {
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
    };
    let mut tries = Tries::new(acts.writer.clock, acts.writer.randomness);
    for _ in 0..MOST_LOST {
        let written = write_tree_step(acts, &tries, tree, &make).await;
        if written != Ok(false) || tries.wait().await.is_err() {
            return;
        }
    }
}
