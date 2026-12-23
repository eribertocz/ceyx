//! The records of an act on folders besides its step: its activity record first, and its
//! announcement and "done" in the feed (STO-3.15, CON-15.4, STO-5.1).

use std::sync::Mutex as StdMutex;

use ceyx_activity_log::record::{Act, ActedOn, Recorder};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Identity;
use ceyx_storage::act::ActWitness;
use ceyx_storage::feed::{FeedRecord, FeedWriter, Outcome};
use ceyx_storage::sequence::{Step, StepPlace};
use ceyx_storage::store::StoreFuture;
use tokio::sync::Mutex;

use crate::entry::identity_of;

/// The activity log and the feed of the server, as an act on folders writes them.
#[derive(Clone, Copy)]
pub struct Witnesses<'a> {
    /// The recorder of the server (STO-8.1).
    pub recorder: &'a Recorder<'a>,
    /// The feed of the server (STO-5.1).
    pub feed: &'a Mutex<FeedWriter<'a>>,
}

/// The step an act on folders is made on, as its plan read it (CON-15.4): the last step of its
/// sequence that is not void. The record names the identity of its body, and the plan reads it
/// again at every start, so it is known only when the record is written.
#[derive(Default)]
pub(crate) struct MadeOn(StdMutex<Option<Identity>>);

impl MadeOn {
    /// Notes that the act is made on `state`, `None` when its sequence has no such step.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock is broken or the body has no identity, which it has.
    pub(crate) fn note(&self, state: Option<&Step>) -> Result<(), Failure> {
        let version = state
            .and_then(|step| step.document().body.as_ref())
            .map(identity_of)
            .transpose()?;
        *self.0.lock().map_err(|_| Failure::internal())? = version;
        Ok(())
    }

    /// The identity noted last.
    fn version(&self) -> Result<Option<Identity>, Failure> {
        self.0
            .lock()
            .map(|version| version.clone())
            .map_err(|_| Failure::internal())
    }
}

/// The witness of one act: its record, written `attempted` before its step (CON-15.4).
pub(crate) struct ActRecords<'a, 'b> {
    /// Where the records go.
    pub(crate) witnesses: Witnesses<'a>,
    /// The act.
    pub(crate) act: Act,
    /// The step the act is made on, for an act on folders, whose `on` is the state a person
    /// receives and no step holds; `None` when the act itself names its version.
    pub(crate) made_on: Option<&'b MadeOn>,
}

impl ActRecords<'_, '_> {
    /// The act as it is recorded: on folders, its object names the step it is made on.
    fn recorded(&self) -> Result<Act, Failure> {
        let mut act = self.act.clone();
        if let (Some(made_on), Some(ActedOn::Item { version, .. })) =
            (self.made_on, act.object.as_mut())
        {
            *version = made_on.version()?;
        }
        Ok(act)
    }

    /// Writes `record` in the feed and waits for it.
    async fn feed(&self, record: FeedRecord) -> Result<(), Failure> {
        let mut feed = self.witnesses.feed.lock().await;
        feed.write(vec![record]).await.failure.map_or(Ok(()), Err)
    }
}

impl ActWitness for ActRecords<'_, '_> {
    fn announce<'a>(&'a self, place: &'a StepPlace) -> StoreFuture<'a, String> {
        Box::pin(async move {
            let record_id = self.witnesses.recorder.attempted(&self.recorded()?).await?;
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
