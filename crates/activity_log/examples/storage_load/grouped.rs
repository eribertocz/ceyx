//! Writing in groups (STO-5.14, STO-8.1): the records a server has waiting, written in one write
//! at most every 50 ms, at most 1 000 in each, every record answered when the write that holds
//! it answered.

use std::future::Future;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant};
use tokio::sync::{mpsc, oneshot};

/// The least time between the starts of two writes (STO-5.14).
pub(crate) const WRITE_SPACING: Duration = Duration::from_millis(50);

/// The most records in one write (STO-5.14, STO-8.6).
pub(crate) const MOST_RECORDS: usize = 1_000;

/// How a write of records answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GroupAnswer {
    /// How many of the records, the first ones, are written.
    pub(crate) written: usize,
    /// Whether the write reported a failure.
    pub(crate) failed: bool,
    /// Whether the write found its feed closed and took a new feed identity (STO-5.9).
    pub(crate) identity_changed: bool,
}

/// A writer of records in groups: the feed writer or the chain writer of a server.
pub(crate) trait GroupWrite: Send {
    /// A record it writes.
    type Record: Send + 'static;

    /// Writes `records`, in order, in one write.
    fn write(&mut self, records: Vec<Self::Record>) -> impl Future<Output = GroupAnswer> + Send;
}

/// What a queue of records carries.
pub(crate) enum Command<Record> {
    /// A record put in waiting, and where to answer whether it was written.
    Put(Record, oneshot::Sender<bool>),
    /// No record follows: the writer ends once what waits is written.
    Stop,
}

/// The receiving end of a queue, which the writer reads.
pub(crate) type Waiting<Record> = mpsc::UnboundedReceiver<Command<Record>>;

/// Where the storage users of a server put the records they want written.
pub(crate) struct GroupQueue<Record> {
    /// The sending end of the queue.
    sender: mpsc::UnboundedSender<Command<Record>>,
}

impl<Record> Clone for GroupQueue<Record> {
    fn clone(&self) -> Self {
        Self {
            sender: self.sender.clone(),
        }
    }
}

/// A new queue: its sending end and what the writer reads.
pub(crate) fn queue<Record>() -> (GroupQueue<Record>, Waiting<Record>) {
    let (sender, receiver) = mpsc::unbounded_channel();
    (GroupQueue { sender }, receiver)
}

impl<Record> GroupQueue<Record> {
    /// Puts `record` in waiting and answers when the write that holds it answered: whether it
    /// is written. A writer that ended writes nothing more.
    pub(crate) async fn put(&self, record: Record) -> bool {
        let (answer, answered) = oneshot::channel();
        if self.sender.send(Command::Put(record, answer)).is_err() {
            return false;
        }
        answered.await.unwrap_or(false)
    }

    /// Tells the writer that nothing follows.
    pub(crate) fn stop(&self) {
        // A writer that already ended needs no stop.
        let _ = self.sender.send(Command::Stop);
    }
}

/// The writes a writer made: when each started, and when each that failed or took a new feed
/// identity started.
#[derive(Clone, Debug, Default)]
pub(crate) struct WriteLog {
    /// The start of every write, in order.
    pub(crate) writes: Vec<MonotonicInstant>,
    /// The start of every write that failed.
    pub(crate) failures: Vec<MonotonicInstant>,
    /// The start of every write that took a new feed identity.
    pub(crate) identity_changes: Vec<MonotonicInstant>,
}

/// The log behind its lock, shared by the writer and the rows that read it.
pub(crate) type SharedLog = Mutex<WriteLog>;

/// What `log` holds now.
pub(crate) fn log_now(log: &SharedLog) -> WriteLog {
    log.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Notes in `log` a write that started at `started`, and how it answered.
fn note(log: &SharedLog, started: MonotonicInstant, answer: GroupAnswer) {
    let mut held = log.lock().unwrap_or_else(PoisonError::into_inner);
    held.writes.push(started);
    if answer.failed {
        held.failures.push(started);
    }
    if answer.identity_changed {
        held.identity_changes.push(started);
    }
}

/// Writes what `waiting` brings with `writer`, in groups, until a stop or until every sender
/// is gone: waits for a record, then until 50 ms after the start of the last write, then writes
/// every record waiting, at most 1 000, in one write, and answers each.
pub(crate) async fn run_groups<Writer: GroupWrite>(
    writer: &mut Writer,
    waiting: &mut Waiting<Writer::Record>,
    clock: &dyn Clock,
    log: &SharedLog,
) {
    let mut last_start: Option<MonotonicInstant> = None;
    while let Some(Command::Put(first, answer)) = waiting.recv().await {
        if let Some(remaining) = last_start
            .and_then(|start| start.checked_add(WRITE_SPACING))
            .and_then(|next| next.duration_since(clock.monotonic()))
        {
            clock.sleep(remaining).await;
        }
        let (records, answers, stop) = take_waiting(first, answer, waiting);
        let started = clock.monotonic();
        last_start = Some(started);
        let answered = writer.write(records).await;
        note(log, started, answered);
        for (place, answer) in answers.into_iter().enumerate() {
            // A record whose putter is gone needs no answer.
            let _ = answer.send(place < answered.written);
        }
        if stop {
            break;
        }
    }
}

/// The records of one write: `first`, then those waiting, at most 1 000 in all; and whether a
/// stop came among them.
fn take_waiting<Record>(
    first: Record,
    answer: oneshot::Sender<bool>,
    waiting: &mut Waiting<Record>,
) -> (Vec<Record>, Vec<oneshot::Sender<bool>>, bool) {
    let mut records = vec![first];
    let mut answers = vec![answer];
    while records.len() < MOST_RECORDS {
        match waiting.try_recv() {
            Ok(Command::Put(record, answer)) => {
                records.push(record);
                answers.push(answer);
            }
            Ok(Command::Stop) => return (records, answers, true),
            Err(_) => break,
        }
    }
    (records, answers, false)
}
