//! The records of the writes of a feed that failed, kept until they are in a feed: the one they
//! were given for or, when another server closed it, the new one (STO-5.9). So no server misses
//! the notice of a session that ended because the write of that notice failed (STO-5.10).

use std::collections::VecDeque;

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{FeedRecordsRecord, FeedRecordsRecordKind};

use super::body::feed_body;
use crate::sequence::{SequenceName, StepNumber, StepRead, read_step};
use crate::store::ObjectStore;

/// The records of one step that was not written, or whose answer was not known.
struct Kept {
    /// The records.
    records: Vec<FeedRecordsRecord>,
    /// The number their step was sent with, `None` when it was never sent.
    sent: Option<StepNumber>,
}

impl Kept {
    /// Whether the step sent with these records is in `feed`.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when that step is damaged; otherwise the failure of the store.
    async fn is_in(&self, store: &dyn ObjectStore, feed: &SequenceName) -> Result<bool, Failure> {
        let Some(number) = self.sent else {
            return Ok(false);
        };
        let StepRead::Found(step) = read_step(store, feed, number).await? else {
            return Ok(false);
        };
        Ok(step.document().body == Some(feed_body(&self.records)?))
    }
}

/// The records kept, in the order they were given.
#[derive(Default)]
pub(super) struct Unwritten(VecDeque<Kept>);

impl Unwritten {
    /// Keeps `records`, whose step was sent with the number `sent`, or not sent. A sign of life
    /// is not kept: it is due again, and says how the server is when it is written (STO-7.5).
    pub(super) fn keep(&mut self, records: Vec<FeedRecordsRecord>, sent: Option<StepNumber>) {
        let lasting = |record: &FeedRecordsRecord| record.kind != FeedRecordsRecordKind::Alive;
        if records.iter().any(lasting) {
            self.0.push_back(Kept { records, sent });
        }
    }

    /// Settles what is kept, once the end of `feed` is read: the records whose step is in it are
    /// written, and the others are still to be written.
    ///
    /// # Errors
    ///
    /// The failure of reading a step, and then everything is kept as it was.
    pub(super) async fn settle(
        &mut self,
        store: &dyn ObjectStore,
        feed: &SequenceName,
    ) -> Result<(), Failure> {
        let mut is_written = Vec::with_capacity(self.0.len());
        for kept in &self.0 {
            is_written.push(kept.is_in(store, feed).await?);
        }
        let mut is_written = is_written.into_iter();
        self.0.retain(|_| !is_written.next().unwrap_or(false));
        for kept in &mut self.0 {
            kept.sent = None;
        }
        Ok(())
    }

    /// Whether nothing is kept.
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The records to write next, before any other.
    pub(super) fn first(&self) -> Option<Vec<FeedRecordsRecord>> {
        self.0.front().map(|kept| kept.records.clone())
    }

    /// Notes that the records of [`Unwritten::first`] are in the feed.
    pub(super) fn first_written(&mut self) {
        self.0.pop_front();
    }

    /// Notes that the step of the records of [`Unwritten::first`] was sent with the number
    /// `sent`, or not sent, and failed.
    pub(super) fn first_failed(&mut self, sent: Option<StepNumber>) {
        if let Some(first) = self.0.front_mut() {
            first.sent = sent;
        }
    }
}
