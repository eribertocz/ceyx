//! A live session known by the name of its sequence alone, read and changed: what the parts of the
//! server that work for a session between its requests ask (CON-9.11, SGN-5.2).

use ceyx_contracts::error::Failure;
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::sequence::{SequenceName, WriteOutcome};
use ceyx_storage::session::{HeldSessions, SealedRead, SessionWrite, write_named_session_step};

use super::record::SessionRecord;
use super::request::{ended, live_record};
use super::sessions::Sessions;

impl Sessions<'_> {
    /// The record of the live session of `sequence`, from memory when it is held (STO-7.7). It moves
    /// no "last used".
    ///
    /// # Errors
    ///
    /// `CYX_SIGN_SESSION_ENDED` for one that ended, by time or otherwise, or never was; the failure
    /// of storage.
    pub async fn live_named(
        &self,
        memory: &mut HeldSessions,
        sequence: &SequenceName,
    ) -> Result<SessionRecord, Failure> {
        let SealedRead::Found(step) = memory.session_named(&self.steps, sequence).await? else {
            return Err(ended());
        };
        let mut record = live_record(&step).map_err(|_| ended())?;
        if let Some(kept) = memory.kept_use_named(sequence) {
            record.last_used = record.last_used.max(kept);
        }
        if self
            .limits
            .ended_by_time(&record, self.steps.clock.wall_time())
        {
            return Err(ended());
        }
        Ok(record)
    }

    /// Changes the record of the live session of `sequence` as `change` says, in a step after its
    /// last one, followed by its notice in `feed` (STO-7.1); nothing is written when `change` answers
    /// `false`. When another server took the step meanwhile, `change` is made again on what it wrote.
    /// The record that results.
    ///
    /// # Errors
    ///
    /// `CYX_SIGN_SESSION_ENDED` as [`Sessions::live_named`]; the failure of storage, that of the
    /// read-only mode included.
    pub async fn change_named(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        sequence: &SequenceName,
        change: &(dyn Fn(&mut SessionRecord) -> bool + Sync),
    ) -> Result<SessionRecord, Failure> {
        loop {
            let SealedRead::Found(last) = memory.session_named(&self.steps, sequence).await? else {
                return Err(ended());
            };
            let mut record = live_record(&last).map_err(|_| ended())?;
            if !change(&mut record) {
                return Ok(record);
            }
            let step = record.step().ok_or_else(Failure::internal)?;
            let SessionWrite { outcome, .. } =
                write_named_session_step(&self.steps, feed, sequence, Some(&last), step).await?;
            match outcome {
                Ok(WriteOutcome::Written(written)) => {
                    memory.hold(written, self.steps.clock.monotonic());
                    return Ok(record);
                }
                Ok(WriteOutcome::Taken(taken)) => {
                    memory.hold(taken, self.steps.clock.monotonic());
                }
                Err(_) => {
                    memory.read_again_named(sequence);
                    return Err(ended());
                }
            }
        }
    }
}
