//! Reading the feeds of a round at the same time, each ahead by batches (STO-5.3, STO-5.13).
//!
//! The steps of every feed followed are read at the same time, in the round's task: the
//! futures borrow the store and are polled together, none spawned. Within one feed, reads go in
//! batches of consecutive step numbers of 1, 1, 1, 2, 4, 8, 8, … steps, all of a batch at the
//! same time, the next batch only when every step of the batch was found. The reading of a feed
//! stops at its first step absent, damaged or failed; what was read after it is dropped.

use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::task::{Context, Poll};

use ceyx_contracts::error::Failure;
use ceyx_storage::sequence::{SequenceName, Step, StepNumber, StepRead, read_step};
use ceyx_storage::store::ObjectStore;

use super::feed::Followed;
use super::ports::Damage;

/// The most steps of one feed read at once. Reading ahead lets a follower keep up with the 20
/// feed objects a second a server may write (STO-5.3, STO-5.14); starting with three batches
/// of one step keeps the reads of a feed that finds 0, 1 or 2 steps in a round at 1, 2 or 3,
/// as one read at a time makes them (STO-5.13).
const MOST_READ_AHEAD: usize = 8;

/// How many batches of one step start the reading of a feed in a round (STO-5.13).
const SINGLE_BATCHES: usize = 3;

/// The read of one step.
type StepFuture<'r> = Pin<Box<dyn Future<Output = Result<StepRead, Failure>> + Send + 'r>>;

/// How the reading of one feed in a round ended.
pub(super) enum Ended {
    /// The next step is absent.
    Absent,
    /// The last step read has the last number: no step can follow it.
    LastNumber,
    /// The next step is damaged (STO-3.7).
    Damaged,
    /// The read of the next step failed with this failure of the store, other than a damaged
    /// step: it ends the round.
    Failed(Failure),
}

/// What a round read of one feed: its steps found, in number order, and how the reading ended.
pub(super) struct FeedRead {
    /// The steps found after the last one read, in number order.
    pub(super) steps: Vec<Step>,
    /// How the reading ended.
    pub(super) ended: Ended,
}

/// One read of a batch: in flight, or answered.
enum Slot<'r> {
    /// The read in flight.
    Reading(StepFuture<'r>),
    /// Its answer.
    Answered(Result<StepRead, Failure>),
}

/// The reading of one feed in a round.
struct FeedAhead<'r> {
    /// The store.
    store: &'r dyn ObjectStore,
    /// The feed.
    sequence: &'r SequenceName,
    /// The number of the first step of the next batch, `None` after the last number.
    next: Option<StepNumber>,
    /// The batches started.
    batches: usize,
    /// The reads of the batch in flight, in number order.
    batch: Vec<Slot<'r>>,
    /// The steps found, in number order.
    steps: Vec<Step>,
    /// How the reading ended, once it did.
    ended: Option<Ended>,
}

impl<'r> FeedAhead<'r> {
    /// The reading of `feed` from the step after its last one read, none started.
    fn new(store: &'r dyn ObjectStore, feed: &'r Followed) -> Self {
        Self {
            store,
            sequence: &feed.sequence,
            next: feed.next_number(),
            batches: 0,
            batch: Vec::new(),
            steps: Vec::new(),
            ended: None,
        }
    }

    /// Whether the store failed with a failure other than a damaged step: it ends the round.
    fn failed(&self) -> bool {
        matches!(self.ended, Some(Ended::Failed(_)))
    }

    /// Starts the next batch: the reads of its consecutive step numbers. `false`, and the
    /// reading ended, when no number is left.
    fn start_batch(&mut self) -> bool {
        let Some(first) = self.next else {
            self.ended = Some(Ended::LastNumber);
            return false;
        };
        let size = batch_size(self.batches);
        self.batches += 1;
        let mut number = Some(first);
        while let Some(current) = number.filter(|_| self.batch.len() < size) {
            let read = read_step(self.store, self.sequence, current);
            self.batch.push(Slot::Reading(Box::pin(read)));
            number = current.next();
        }
        self.next = number;
        true
    }

    /// Polls the reads of the batch, and starts the next batch while every step of one was
    /// found. Ready when the reading ended.
    fn poll(&mut self, context: &mut Context<'_>) -> Poll<()> {
        loop {
            if self.ended.is_some() {
                return Poll::Ready(());
            }
            if self.batch.is_empty() && !self.start_batch() {
                return Poll::Ready(());
            }
            for slot in &mut self.batch {
                if let Slot::Reading(read) = slot
                    && let Poll::Ready(answer) = read.as_mut().poll(context)
                {
                    *slot = Slot::Answered(answer);
                }
            }
            if !self.settle_batch() {
                return Poll::Pending;
            }
        }
    }

    /// Takes the answers of the batch in number order while each is a step found, up to the
    /// first read in flight. `false` when a read before the first step not found is still in
    /// flight; otherwise the batch is over: every step was found, or the reading ended at the
    /// first one not found and the reads after it are dropped.
    fn settle_batch(&mut self) -> bool {
        let first_open = self.batch.iter().position(|slot| match slot {
            Slot::Reading(_) => true,
            Slot::Answered(answer) => !matches!(answer, Ok(StepRead::Found(_))),
        });
        if let Some(open) = first_open
            && matches!(self.batch[open], Slot::Reading(_))
        {
            return false;
        }
        for slot in std::mem::take(&mut self.batch) {
            let Slot::Answered(answer) = slot else {
                break;
            };
            match answer {
                Ok(StepRead::Found(step)) => self.steps.push(step),
                Ok(StepRead::Absent) => {
                    self.ended = Some(Ended::Absent);
                    break;
                }
                Err(failure) => {
                    self.ended = Some(match Damage::default().absorb(failure) {
                        Ok(()) => Ended::Damaged,
                        Err(failure) => Ended::Failed(failure),
                    });
                    break;
                }
            }
        }
        true
    }

    /// What was read, once the reading ended.
    fn into_read(self) -> Option<FeedRead> {
        self.ended.map(|ended| FeedRead {
            steps: self.steps,
            ended,
        })
    }
}

/// The size of batch `started` of a feed in a round, counted from 0: 1, 1, 1, 2, 4, 8, 8, …
fn batch_size(started: usize) -> usize {
    let doublings = started.saturating_sub(SINGLE_BATCHES - 1);
    (0..doublings).fold(1, |size, _| (size * 2).min(MOST_READ_AHEAD))
}

/// Reads the steps of every feed of `feeds` after its last one read, all at the same time
/// (STO-5.3), each ahead by batches. One [`FeedRead`] per feed, in the order of `feeds`, up to
/// the first feed whose read failed with a failure other than a damaged step: the feeds after
/// it are dropped, read again at the next round.
pub(super) async fn read_feeds(store: &dyn ObjectStore, feeds: &[Followed]) -> Vec<FeedRead> {
    let mut reading: Vec<FeedAhead<'_>> = feeds
        .iter()
        .map(|feed| FeedAhead::new(store, feed))
        .collect();
    poll_fn(|context| {
        let mut ready = true;
        for feed in &mut reading {
            ready &= feed.poll(context).is_ready();
            if feed.failed() {
                break;
            }
        }
        if ready {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    })
    .await;
    let mut read = Vec::with_capacity(reading.len());
    for feed in reading {
        let failed = feed.failed();
        match feed.into_read() {
            Some(feed_read) => read.push(feed_read),
            None => break,
        }
        if failed {
            break;
        }
    }
    read
}
