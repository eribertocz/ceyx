//! The records of an act on folders besides its step: its activity record first, and its
//! announcement and "done" in the feed (STO-3.15, CON-15.4, STO-5.1).

use ceyx_activity_log::record::{Act, Recorder};
use ceyx_contracts::error::Failure;
use ceyx_storage::act::ActWitness;
use ceyx_storage::feed::{FeedRecord, FeedWriter, Outcome};
use ceyx_storage::sequence::StepPlace;
use ceyx_storage::store::StoreFuture;
use tokio::sync::Mutex;

/// The activity log and the feed of the server, as an act on folders writes them.
#[derive(Clone, Copy)]
pub struct Witnesses<'a> {
    /// The recorder of the server (STO-8.1).
    pub recorder: &'a Recorder<'a>,
    /// The feed of the server (STO-5.1).
    pub feed: &'a Mutex<FeedWriter<'a>>,
}

/// The witness of one act: its record, written `attempted` before its step (CON-15.4).
pub(super) struct ActRecords<'a> {
    /// Where the records go.
    pub(super) witnesses: Witnesses<'a>,
    /// The act.
    pub(super) act: Act,
}

impl ActRecords<'_> {
    /// Writes `record` in the feed and waits for it.
    async fn feed(&self, record: FeedRecord) -> Result<(), Failure> {
        let mut feed = self.witnesses.feed.lock().await;
        feed.write(vec![record]).await.failure.map_or(Ok(()), Err)
    }
}

impl ActWitness for ActRecords<'_> {
    fn announce<'a>(&'a self, place: &'a StepPlace) -> StoreFuture<'a, String> {
        Box::pin(async move {
            let record_id = self.witnesses.recorder.attempted(&self.act).await?;
            self.feed(FeedRecord::Announcement {
                sequence: place.sequence.clone(),
                number: place.number,
            })
            .await?;
            Ok(record_id.as_str().to_owned())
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
