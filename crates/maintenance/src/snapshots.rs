//! The turn of snapshots (STO-5.5, CON-53.3, CON-54): when due, the index of this server is
//! written as a snapshot, then a step of `work/snapshots` names it and commits it.

use ceyx_contracts::error::Failure;
use ceyx_index::snapshot::{IndexContent, SnapshotTaken, take_snapshot};
use ceyx_storage::work::{Work, WorkStep, read_work, snapshots_due, take_work};

use crate::turn::Turns;

/// How a turn of snapshots ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Snapshotted {
    /// No snapshot was due.
    NotDue,
    /// The snapshot would pass a limit, or another server named one first: the next turn tries
    /// again.
    NotTaken,
    /// This server wrote a snapshot and its step.
    Written,
}

impl Turns<'_, '_> {
    /// The turn of snapshots, of the index `content`, whose feeds hold `records_after` records
    /// after the positions of the last snapshot (CON-53.4).
    ///
    /// # Errors
    ///
    /// The failures of storage and of the feed.
    pub async fn snapshots_turn(
        &self,
        content: &IndexContent,
        records_after: u64,
    ) -> Result<Snapshotted, Failure> {
        let store = self.writer.store;
        let held = read_work(store, Work::Snapshots).await?;
        let due = snapshots_due(
            self.writer.clock,
            &held,
            self.settings.snapshot_every,
            records_after,
            self.settings.snapshot_records,
        )?;
        if !due {
            return Ok(Snapshotted::NotDue);
        }
        let SnapshotTaken::Written(snapshot) =
            take_snapshot(store, self.condemned, content).await?
        else {
            return Ok(Snapshotted::NotTaken);
        };
        match take_work(self.writer, &held, &WorkStep::Snapshots { snapshot }).await? {
            Some(step) => {
                self.notice(&step).await?;
                Ok(Snapshotted::Written)
            }
            None => Ok(Snapshotted::NotTaken),
        }
    }
}
