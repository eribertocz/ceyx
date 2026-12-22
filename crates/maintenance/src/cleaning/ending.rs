//! The end of a whole sequence of the library by the work of the server (STO-9.8): its step
//! `removed`, announced in the feed as any step that changes what a list answers (STO-5.1), so
//! that the index of every server drops the item.

use ceyx_contracts::error::Failure;
use ceyx_storage::feed::{FeedRecord, FeedWriter, Outcome};
use ceyx_storage::removal::remove_sequence;
use ceyx_storage::sequence::{Step, StepNumber, StepWriter, WriteOutcome};
use tokio::sync::Mutex;

/// What ending a sequence needs.
#[derive(Clone, Copy)]
pub(super) struct Ending<'a, 'f> {
    /// The writer of the server.
    pub(super) writer: &'a StepWriter<'a>,
    /// The feed of the server.
    pub(super) feed: &'a Mutex<FeedWriter<'f>>,
}

impl Ending<'_, '_> {
    /// Ends the sequence whose last step is `last` with `removed`: announced, created, then
    /// "done" (STO-3.15). `false` when another step took its number: the sequence goes on.
    ///
    /// # Errors
    ///
    /// The failures of the feed and of [`StepWriter::write`]; [`Failure::internal`] when the
    /// sequence has no number left.
    pub(super) async fn end(&self, last: &Step) -> Result<bool, Failure> {
        let sequence = last.sequence();
        let number: StepNumber = last.number().next().ok_or_else(Failure::internal)?;
        self.tell(FeedRecord::Announcement {
            sequence: sequence.clone(),
            number,
        })
        .await?;
        let written = remove_sequence(self.writer, sequence, Some(last)).await?;
        let ended = matches!(written, WriteOutcome::Written(_));
        self.tell(FeedRecord::Done {
            sequence: sequence.clone(),
            number,
            outcome: if ended {
                Outcome::Done
            } else {
                Outcome::Abandoned
            },
        })
        .await?;
        Ok(ended)
    }

    /// Writes `record` in the feed and waits for it.
    pub(super) async fn tell(&self, record: FeedRecord) -> Result<(), Failure> {
        let mut feed = self.feed.lock().await;
        feed.write(vec![record]).await.failure.map_or(Ok(()), Err)
    }
}
