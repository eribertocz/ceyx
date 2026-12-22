//! The recorder of one server: the one writer of its chain, which lives as long as the process
//! (STO-8.1, STO-8.3, CON-15.4, CON-15.9).

use std::sync::Mutex;

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordActingCommand, ActivityRecordDocument, ActivityRecordOutcome,
    Uuid,
};
use ceyx_storage::sequence::StepWriter;
use ceyx_telemetry::{ActivityOutcome, Metrics};
use tokio::sync::Mutex as AsyncMutex;
use tokio::sync::oneshot;

use super::act::{Act, Actor};
use super::document::{Stored, record_of};
use super::refusals::{Minute, Noted, Refusals, Summed};
use crate::chain::records::{identifier, instant, safe_count};
use crate::chain::{ChainWriter, WriteReport};

/// A record waiting for its step, and who waits for it.
struct Pending {
    /// The record.
    record: ActivityRecordDocument,
    /// Where its outcome is sent; none for a record no act waits for.
    answer: Option<oneshot::Sender<Result<(), Failure>>>,
}

/// How an act without an item step ended (CON-15.4): `sign_in`, `sign_out`, `sessions_ended`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended<'a> {
    /// It was done.
    Done,
    /// It failed with this failure.
    Failed(&'a Failure),
}

/// The recorder of one server (STO-8.1): the only writer of its chains, built once when the
/// server starts and closed when it stops (ADM-8.6). Every record waiting when its writer is
/// free goes into one step of the chain (STO-8.1, STO-5.14), and each act waits for its own.
///
/// Nothing here logs a record.
pub struct Recorder<'a> {
    /// The chain writer, held by the one call that writes.
    writer: AsyncMutex<ChainWriter<'a>>,
    /// The records waiting for the writer.
    waiting: Mutex<Vec<Pending>>,
    /// The refusals of the current minute (CON-15.9).
    refusals: Mutex<Refusals>,
    /// The clock port.
    clock: &'a dyn Clock,
    /// The randomness port.
    randomness: &'a dyn Randomness,
    /// The feed identity of the server (STO-5.1).
    server: Uuid,
    /// The metrics of the server (ADM-6.4).
    metrics: Metrics,
}

impl<'a> Recorder<'a> {
    /// The recorder of the server of `steps`, with no chain yet, counting in `metrics`.
    #[must_use]
    pub fn new(steps: StepWriter<'a>, metrics: Metrics) -> Self {
        let (clock, randomness, server) = (steps.clock, steps.randomness, steps.server.clone());
        Self {
            writer: AsyncMutex::new(ChainWriter::new(steps)),
            waiting: Mutex::new(Vec::new()),
            refusals: Mutex::new(Refusals::default()),
            clock,
            randomness,
            server,
            metrics,
        }
    }

    /// Records `act`, which changes a stored item, with the outcome `attempted`, before it is
    /// done, and answers its `record_id`: the item's step names it and is the commit point
    /// (CON-15.4). The act goes on only once this answers.
    ///
    /// # Errors
    ///
    /// `CYX_ACT_UNAVAILABLE` when the record cannot be written: the act is not done.
    /// [`Failure::internal`] for an act without an item step, or a record over its limits, a
    /// defect of the caller (CON-15.14).
    pub async fn attempted(&self, act: &Act) -> Result<Uuid, Failure> {
        if !act.act.has_item_step() {
            return Err(Failure::internal());
        }
        let record = record_of(act, Stored::Attempted, self.clock, self.randomness)?;
        let record_id = record.record_id.clone();
        self.write(record).await?;
        Ok(record_id)
    }

    /// Records `act`, which has no item step, once with its final outcome, before it is
    /// answered (CON-15.4).
    ///
    /// # Errors
    ///
    /// `CYX_ACT_UNAVAILABLE` when the record cannot be written. [`Failure::internal`] for an
    /// act with an item step, or a record over its limits.
    pub async fn ended(&self, act: &Act, ended: Ended<'_>) -> Result<(), Failure> {
        if act.act.has_item_step() {
            return Err(Failure::internal());
        }
        let stored = match ended {
            Ended::Done => Stored::Done,
            Ended::Failed(failure) => Stored::Failed(failure),
        };
        let record = record_of(act, stored, self.clock, self.randomness)?;
        self.write(record).await
    }

    /// Records that `act` was refused with `refusal` (CON-15.9). A person's refusals are
    /// recorded at most 10 a minute; the others of that minute are summed into one
    /// `refusals_summed`, written with the first record after that minute ends, or when the
    /// chain closes. A refusal of a request without a valid session is never recorded: it is
    /// counted by its door (ADM-6.4).
    ///
    /// # Errors
    ///
    /// `CYX_ACT_UNAVAILABLE` when the record cannot be written; [`Failure::internal`] for a
    /// record over its limits.
    pub async fn refused(&self, act: &Act, refusal: &Failure) -> Result<(), Failure> {
        let record = record_of(act, Stored::Refused(refusal), self.clock, self.randomness)?;
        if let Actor::Person(person) = &act.actor {
            let minute = Minute::of(self.clock.wall_time());
            let (noted, due) =
                self.note_refusal(|refusals| refusals.note(person, &act.door, *refusal, minute))?;
            self.queue_summed(due)?;
            if noted == Noted::Summed {
                return Ok(());
            }
        }
        self.write(record).await
    }

    /// Records that the cleaning work of this server removed `count` records past their
    /// keeping time, by whole days (CON-15.5, STO-8.5): `records_removed`, with `actor` of kind
    /// `system` and `door` `server`.
    ///
    /// # Errors
    ///
    /// `CYX_ACT_UNAVAILABLE` when the record cannot be written.
    pub async fn records_removed(&self, count: usize) -> Result<(), Failure> {
        let record = self.counted_record(
            ActivityRecordAct::RecordsRemoved,
            &Actor::System(self.server.clone()),
            &super::act::Door::Server,
            count,
        )?;
        self.write(record).await
    }

    /// Records that the command `command` removed `count` records past their keeping time, as
    /// [`Recorder::records_removed`] does for a server (ADM-7.16): `actor` of kind `operator`
    /// and `door` `command`.
    ///
    /// # Errors
    ///
    /// `CYX_ACT_UNAVAILABLE` when the record cannot be written.
    pub async fn records_removed_by(
        &self,
        command: ActivityRecordActingCommand,
        count: usize,
    ) -> Result<(), Failure> {
        let record = self.counted_record(
            ActivityRecordAct::RecordsRemoved,
            &Actor::Operator(command),
            &super::act::Door::Command,
            count,
        )?;
        self.write(record).await
    }

    /// Closes the chain of the server (STO-8.3, ADM-8.6), after writing every sum of refusals
    /// still counted. Nothing is written after it until the next record opens a chain.
    ///
    /// # Errors
    ///
    /// Those of [`ChainWriter::close`], and `CYX_ACT_UNAVAILABLE` when the sums cannot be
    /// written.
    pub async fn close(&self) -> Result<(), Failure> {
        let summed = self.note_refusal(|refusals| ((), refusals.all()))?.1;
        self.queue_summed(summed)?;
        let mut writer = self.writer.lock().await;
        let report = write_waiting(&mut writer, self.take_waiting()?).await;
        self.count(report.as_ref());
        writer.close().await
    }

    /// Writes `record` with every record waiting, and waits for its outcome.
    async fn write(&self, record: ActivityRecordDocument) -> Result<(), Failure> {
        let minute = Minute::of(self.clock.wall_time());
        let due = self.note_refusal(|refusals| ((), refusals.due(minute)))?.1;
        self.queue_summed(due)?;
        let (sender, receiver) = oneshot::channel();
        self.queue(Pending {
            record,
            answer: Some(sender),
        })?;
        {
            let mut writer = self.writer.lock().await;
            let report = write_waiting(&mut writer, self.take_waiting()?).await;
            self.count(report.as_ref());
        }
        receiver.await.unwrap_or_else(|_| Err(Failure::internal()))
    }

    /// Counts the records `report` wrote, by their stored outcome (ADM-6.4).
    fn count(&self, report: Option<&Written>) {
        let Some(written) = report else {
            return;
        };
        for outcome in &written.outcomes {
            self.metrics.activity_recorded(*outcome);
        }
    }

    /// Runs `change` on the refusals.
    fn note_refusal<T>(
        &self,
        change: impl FnOnce(&mut Refusals) -> (T, Vec<Summed>),
    ) -> Result<(T, Vec<Summed>), Failure> {
        let mut refusals = self.refusals.lock().map_err(|_| Failure::internal())?;
        Ok(change(&mut refusals))
    }

    /// Queues one `refusals_summed` for each of `summed`, which no act waits for.
    fn queue_summed(&self, summed: Vec<Summed>) -> Result<(), Failure> {
        for sum in summed {
            let record = self.summed_record(&sum)?;
            self.queue(Pending {
                record,
                answer: None,
            })?;
        }
        Ok(())
    }

    /// The record `refusals_summed` of `sum` (CON-15.9): `refused`, with the code of the first
    /// refusal it sums.
    fn summed_record(&self, sum: &Summed) -> Result<ActivityRecordDocument, Failure> {
        let count = usize::try_from(sum.count).map_err(|_| Failure::internal())?;
        let mut record = self.counted_record(
            ActivityRecordAct::RefusalsSummed,
            &Actor::Person(sum.person.clone()),
            &sum.door,
            count,
        )?;
        record.outcome = ActivityRecordOutcome::Refused;
        record.error = Some(sum.refusal.code_text().to_owned());
        Ok(record)
    }

    /// A record `act` of `actor` through `door`, done, with `count` and no `object`.
    fn counted_record(
        &self,
        act: ActivityRecordAct,
        actor: &Actor,
        door: &super::act::Door,
        count: usize,
    ) -> Result<ActivityRecordDocument, Failure> {
        let (door, program) = door.fields();
        Ok(ActivityRecordDocument {
            act,
            actor: actor.acting(),
            after: None,
            at: instant(self.clock)?,
            before: None,
            chains: None,
            contract: ceyx_contracts::generated::ActivityRecordContract::CeyxActivityRecord,
            contract_version: "1.0.0".to_owned(),
            count: Some(safe_count(count)?),
            door,
            error: None,
            object: None,
            outcome: ActivityRecordOutcome::Done,
            previous: None,
            program,
            receipts: None,
            record_id: identifier(self.clock, self.randomness)?,
            request_id: identifier(self.clock, self.randomness)?,
            signature: None,
        })
    }

    /// Adds `pending` to the records waiting.
    fn queue(&self, pending: Pending) -> Result<(), Failure> {
        self.waiting
            .lock()
            .map_err(|_| Failure::internal())?
            .push(pending);
        Ok(())
    }

    /// Takes every record waiting.
    fn take_waiting(&self) -> Result<Vec<Pending>, Failure> {
        Ok(std::mem::take(
            &mut *self.waiting.lock().map_err(|_| Failure::internal())?,
        ))
    }
}

/// The stored outcomes of the records a write put in the chain.
struct Written {
    /// One per record written.
    outcomes: Vec<ActivityOutcome>,
}

/// Writes `pending` with `writer` and sends each its outcome; `None` when nothing waited.
async fn write_waiting(writer: &mut ChainWriter<'_>, pending: Vec<Pending>) -> Option<Written> {
    if pending.is_empty() {
        return None;
    }
    let (records, answers): (Vec<_>, Vec<_>) = pending
        .into_iter()
        .map(|pending| (pending.record, pending.answer))
        .unzip();
    let outcomes: Vec<ActivityOutcome> = records.iter().map(stored_outcome).collect();
    let WriteReport { written, failure } = writer.write(records).await;
    for (place, answer) in answers.into_iter().enumerate() {
        let outcome = if place < written {
            Ok(())
        } else {
            Err(failure.unwrap_or_else(Failure::internal))
        };
        if let Some(answer) = answer {
            let _ = answer.send(outcome);
        }
    }
    Some(Written {
        outcomes: outcomes.into_iter().take(written).collect(),
    })
}

/// The stored outcome of `record`, as the metric counts it.
fn stored_outcome(record: &ActivityRecordDocument) -> ActivityOutcome {
    match record.outcome {
        ActivityRecordOutcome::Attempted => ActivityOutcome::Attempted,
        ActivityRecordOutcome::Refused => ActivityOutcome::Refused,
        ActivityRecordOutcome::Failed => ActivityOutcome::Failed,
        ActivityRecordOutcome::Done | ActivityRecordOutcome::NotDone => ActivityOutcome::Done,
    }
}

/// The future of a record.
pub type RecordFuture<'a> =
    std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), Failure>> + Send + 'a>>;

/// What a door needs of the recorder of its server: the acts without an item step and the
/// refusals, as [`Recorder::ended`] and [`Recorder::refused`] record them.
pub trait Recording: Send + Sync {
    /// Records `act` once with its final outcome (CON-15.4).
    ///
    /// # Errors
    ///
    /// As [`Recorder::ended`].
    fn ended<'a>(&'a self, act: &'a Act, ended: Ended<'a>) -> RecordFuture<'a>;

    /// Records that `act` was refused with `refusal` (CON-15.9).
    ///
    /// # Errors
    ///
    /// As [`Recorder::refused`].
    fn refused<'a>(&'a self, act: &'a Act, refusal: &'a Failure) -> RecordFuture<'a>;
}

impl Recording for Recorder<'_> {
    fn ended<'a>(&'a self, act: &'a Act, ended: Ended<'a>) -> RecordFuture<'a> {
        Box::pin(Recorder::ended(self, act, ended))
    }

    fn refused<'a>(&'a self, act: &'a Act, refusal: &'a Failure) -> RecordFuture<'a> {
        Box::pin(Recorder::refused(self, act, refusal))
    }
}
