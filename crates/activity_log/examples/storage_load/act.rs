//! An announced act on an item of the measurement, in the order of STO-3.15: read the next step,
//! write the record `attempted` and the announcement, create the step, write "done".

use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::MonotonicInstant;
use ceyx_contracts::generated::{ActivityRecordDocument, Uuid};
use ceyx_storage::feed::{FeedRecord, Outcome};
use ceyx_storage::sequence::{
    NewStep, SequenceName, Step, StepHolding, StepNumber, StepPlace, StepRead, StepWriter,
    WriteOutcome, read_step,
};
use tokio::sync::Mutex;

use crate::act_documents::{ActDocuments, new_uuid};
use crate::delayed_store::DelayedStore;
use crate::follow::ITEM_PREFIX;
use crate::grouped::GroupQueue;
use crate::servers::Ports;

/// The time after its announcement past which an act does not send its "create" (STO-3.16).
const ABANDON_AFTER: Duration = Duration::from_secs(10);

/// What a server acts with.
pub(crate) struct ActServer {
    /// The store of the server, delayed and counted.
    pub(crate) store: Arc<DelayedStore>,
    /// The ports.
    pub(crate) ports: Ports,
    /// The feed identity of the server, for its step writer (STO-5.1).
    pub(crate) identity: Uuid,
    /// The records waiting for its feed.
    pub(crate) feed: GroupQueue<FeedRecord>,
    /// The records waiting for its chain.
    pub(crate) chain: GroupQueue<ActivityRecordDocument>,
    /// The documents of the acts.
    pub(crate) documents: Arc<ActDocuments>,
}

/// An item of the measurement, `items/<uuid>`, and its last step, which only its server writes.
pub(crate) struct Item {
    /// Its sequence.
    sequence: SequenceName,
    /// Its last step, `None` before its first; held for the whole of an act.
    last: Mutex<Option<Step>>,
}

impl Item {
    /// A new item, its uuid from `ports`.
    ///
    /// # Errors
    ///
    /// The failure of the identifier or of the name.
    pub(crate) fn new(ports: &Ports) -> Result<Self, ceyx_contracts::error::Failure> {
        let uuid = new_uuid(ports)?;
        Ok(Self {
            sequence: SequenceName::new(&format!("{ITEM_PREFIX}{}", uuid.as_str()))?,
            last: Mutex::new(None),
        })
    }
}

/// An act that answered.
#[derive(Clone, Debug)]
pub(crate) struct ActAnswer {
    /// The step it created.
    pub(crate) place: StepPlace,
    /// When it answered.
    pub(crate) answered: MonotonicInstant,
    /// Its time, from reading the next step to its answer.
    pub(crate) time: Duration,
}

/// Why an act did not end done: a code of storage, or what happened.
pub(crate) type ActFailure = String;

/// The text of a failure of the store.
fn code_of(failure: &ceyx_contracts::error::Failure) -> ActFailure {
    failure.code_text().to_owned()
}

/// Makes one act on `item` from `server` (STO-3.15) and answers its step, its answer and its
/// time; the content of step 3 is none.
///
/// # Errors
///
/// What made the act fail: a failure of the store, a record not written, a step found or taken
/// (nothing competes), or an act abandoned after 10 seconds (STO-3.16).
pub(crate) async fn act(server: &ActServer, item: &Item) -> Result<ActAnswer, ActFailure> {
    let clock = &*server.ports.clock;
    let mut last = item.last.lock().await;
    let started = clock.monotonic();
    let number = next_number(server, &item.sequence, last.as_ref()).await?;
    let record = server
        .documents
        .attempted(&server.ports)
        .map_err(|failure| code_of(&failure))?;
    let record_id = record.record_id.as_str().to_owned();
    let announcement = FeedRecord::Announcement {
        sequence: item.sequence.clone(),
        number,
    };
    let announced = clock.monotonic();
    let (recorded, announced_written) =
        tokio::join!(server.chain.put(record), server.feed.put(announcement));
    if !(recorded && announced_written) {
        return Err("record not written".to_owned());
    }
    let place = StepPlace {
        sequence: item.sequence.clone(),
        number,
    };
    let step = create(server, &place, last.as_ref(), record_id, announced).await?;
    *last = Some(step);
    let done = FeedRecord::Done {
        sequence: item.sequence.clone(),
        number,
        outcome: Outcome::Done,
    };
    if !server.feed.put(done).await {
        return Err("done not written".to_owned());
    }
    let answered = clock.monotonic();
    Ok(ActAnswer {
        place,
        answered,
        time: answered.duration_since(started).unwrap_or_default(),
    })
}

/// The number of the step after `last` in `sequence`, read from storage and absent (step 1 of
/// STO-3.15).
///
/// # Errors
///
/// A step found there, which nothing else writes, or a failure of the store.
async fn next_number(
    server: &ActServer,
    sequence: &SequenceName,
    last: Option<&Step>,
) -> Result<StepNumber, ActFailure> {
    let number = last
        .map_or(Some(StepNumber::FIRST), |step| step.number().next())
        .ok_or_else(|| "no next step".to_owned())?;
    match read_step(&*server.store, sequence, number).await {
        Ok(StepRead::Absent) => Ok(number),
        Ok(StepRead::Found(_)) => Err("step found".to_owned()),
        Err(failure) => Err(code_of(&failure)),
    }
}

/// Creates step `place` after `last`, a `state` holding the entry and `record_id`, unless 10
/// seconds passed since `announced`: then "done" says `abandoned` (STO-3.16).
///
/// # Errors
///
/// An act abandoned, a step taken, or a failure of the store.
async fn create(
    server: &ActServer,
    place: &StepPlace,
    last: Option<&Step>,
    record_id: String,
    announced: MonotonicInstant,
) -> Result<Step, ActFailure> {
    let clock = &*server.ports.clock;
    let waited = clock
        .monotonic()
        .duration_since(announced)
        .unwrap_or_default();
    if waited > ABANDON_AFTER {
        let abandoned = FeedRecord::Done {
            sequence: place.sequence.clone(),
            number: place.number,
            outcome: Outcome::Abandoned,
        };
        server.feed.put(abandoned).await;
        return Err("abandoned".to_owned());
    }
    let writer = StepWriter {
        store: &*server.store,
        clock,
        randomness: &*server.ports.randomness,
        server: server.identity.clone(),
    };
    let step = NewStep {
        holding: StepHolding::State(server.documents.entry()),
        record_id: Some(record_id),
        claim: None,
    };
    match writer.write(&place.sequence, last, step).await {
        Ok(WriteOutcome::Written(step)) => Ok(step),
        Ok(WriteOutcome::Taken(_)) => Err("step taken".to_owned()),
        Err(failure) => Err(code_of(&failure)),
    }
}
