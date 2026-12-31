//! The recorder of one server: the one writer of its chain, which lives as long as the process
//! (STO-8.1, STO-8.3, CON-15.4, CON-15.9).

use std::sync::Mutex;

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordActingCommand, ActivityRecordDocument, ActivityRecordOutcome,
    ActivityRecordPersonIdentity, Uuid,
};
use ceyx_storage::sequence::StepWriter;
use ceyx_telemetry::Metrics;
use tokio::sync::Mutex as AsyncMutex;
use tokio::sync::oneshot;

use super::act::{Act, Actor};
use super::document::{Stored, record_of};
use super::refusals::{Minute, Noted, Refusals, Summed};
use super::writing::{Pending, Writing};
use crate::chain::records::{check_given, identifier, instant, safe_count};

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
    /// The chain writer and what it writes, held by the one call that writes.
    writing: AsyncMutex<Writing<'a>>,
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
            writing: AsyncMutex::new(Writing::new(steps)),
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

    /// Records that the receipts `receipts`, each the `Accipiter-Request-Id` of the answer it is of, did
    /// not verify in the request `request_id` of `person` (RCT-2.5): `receipt_failed`, through the
    /// browser. It holds no figure.
    ///
    /// # Errors
    ///
    /// `CYX_ACT_UNAVAILABLE` when the record cannot be written; [`Failure::internal`] for a record over
    /// its limits.
    pub async fn receipt_failed(
        &self,
        person: ActivityRecordPersonIdentity,
        request_id: &Uuid,
        receipts: Vec<Uuid>,
    ) -> Result<(), Failure> {
        let act = ActivityRecordAct::ReceiptFailed;
        let door = super::act::Door::Browser;
        let record = self.counted_record(act, &Actor::Person(person), &door, 0)?;
        self.write(ActivityRecordDocument {
            count: None,
            error: Some(ErrorCode::RCT_INVALID.as_str().to_owned()),
            outcome: ActivityRecordOutcome::Failed,
            receipts: Some(receipts),
            request_id: request_id.clone(),
            ..record
        })
        .await
    }

    /// Closes the chain of the server (STO-8.3, ADM-8.6), after writing every sum of refusals
    /// still counted. Nothing is written after it until the next record opens a chain.
    ///
    /// # Errors
    ///
    /// Those of [`ChainWriter::close`](crate::chain::ChainWriter::close), and `CYX_ACT_UNAVAILABLE` when the sums cannot be
    /// written.
    pub async fn close(&self) -> Result<(), Failure> {
        let summed = self.note_refusal(|refusals| ((), refusals.all()))?.1;
        self.queue_summed(summed)?;
        let mut writing = self.writing.lock().await;
        writing.write(self.take_waiting()?, &self.metrics).await;
        writing.close().await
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
            let mut writing = self.writing.lock().await;
            writing.write(self.take_waiting()?, &self.metrics).await;
        }
        receiver.await.unwrap_or_else(|_| Err(Failure::internal()))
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

    /// Adds `pending` to the records waiting, once checked, so that one record no step can hold
    /// never keeps the others from being written.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] for such a record, a defect of the caller.
    fn queue(&self, pending: Pending) -> Result<(), Failure> {
        check_given(std::slice::from_ref(&pending.record))?;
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
