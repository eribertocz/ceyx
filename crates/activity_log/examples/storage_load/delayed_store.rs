//! The store of one author: a server's store with the delay of STO-12.1 before every request,
//! the lost answers of STO-12.3 on "create", and the count of every request and its bytes
//! (STO-12.4).

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use ceyx_clock_and_randomness::{Clock, Randomness, random_bytes};
use ceyx_contracts::error::Failure;
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use crate::delay::draw_delay;

/// A `Created` is made `Unclear` when its draw is below this: 1 % of the values of a `u32`.
const LOST_BELOW: u32 = u32::MAX / 100 + 1;

/// The requests of one author by kind, and their bytes.
#[derive(Debug, Default)]
pub(crate) struct RequestCount {
    /// The requests "create".
    creates: AtomicU64,
    /// The requests "read".
    reads: AtomicU64,
    /// The requests "list".
    lists: AtomicU64,
    /// The requests "delete".
    deletes: AtomicU64,
    /// The bytes sent by "create".
    bytes_sent: AtomicU64,
    /// The bytes received by "read".
    bytes_received: AtomicU64,
    /// The answers `Created` made `Unclear`.
    lost_answers: AtomicU64,
}

/// What a [`RequestCount`] holds at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Requests {
    /// The requests "create".
    pub(crate) creates: u64,
    /// The requests "read".
    pub(crate) reads: u64,
    /// The requests "list".
    pub(crate) lists: u64,
    /// The requests "delete".
    pub(crate) deletes: u64,
    /// The bytes sent by "create".
    pub(crate) bytes_sent: u64,
    /// The bytes received by "read".
    pub(crate) bytes_received: u64,
    /// The answers `Created` made `Unclear`.
    pub(crate) lost_answers: u64,
}

impl Requests {
    /// The requests of every kind.
    pub(crate) const fn total(&self) -> u64 {
        self.creates + self.reads + self.lists + self.deletes
    }
}

impl RequestCount {
    /// What the count holds now.
    pub(crate) fn now(&self) -> Requests {
        Requests {
            creates: self.creates.load(Ordering::SeqCst),
            reads: self.reads.load(Ordering::SeqCst),
            lists: self.lists.load(Ordering::SeqCst),
            deletes: self.deletes.load(Ordering::SeqCst),
            bytes_sent: self.bytes_sent.load(Ordering::SeqCst),
            bytes_received: self.bytes_received.load(Ordering::SeqCst),
            lost_answers: self.lost_answers.load(Ordering::SeqCst),
        }
    }
}

/// Adds `amount` to `counter`.
fn add(counter: &AtomicU64, amount: u64) {
    counter.fetch_add(amount, Ordering::SeqCst);
}

/// The length of `bytes`, as a count.
fn length(bytes: &[u8]) -> u64 {
    u64::try_from(bytes.len()).unwrap_or(u64::MAX)
}

/// A server's store as one author uses it: every request waits a drawn delay first, with
/// [`Clock::sleep`], and is counted; 1 % of the answers `Created` are lost.
pub(crate) struct DelayedStore {
    /// The server's store.
    inner: Arc<dyn ObjectStore>,
    /// The clock that waits.
    clock: Arc<dyn Clock>,
    /// The randomness of the delays and of the lost answers.
    randomness: Arc<dyn Randomness>,
    /// The requests of the author.
    count: RequestCount,
}

impl DelayedStore {
    /// The store of an author on `inner`, with `clock` and `randomness`.
    pub(crate) fn new(
        inner: Arc<dyn ObjectStore>,
        clock: Arc<dyn Clock>,
        randomness: Arc<dyn Randomness>,
    ) -> Self {
        Self {
            inner,
            clock,
            randomness,
            count: RequestCount::default(),
        }
    }

    /// The requests of the author so far.
    pub(crate) fn requests(&self) -> Requests {
        self.count.now()
    }

    /// Waits the delay of one request.
    async fn wait(&self) -> Result<(), Failure> {
        let delay = draw_delay(&*self.randomness)?;
        self.clock.sleep(delay).await;
        Ok(())
    }

    /// Whether this answer `Created` is lost (STO-12.3).
    fn lost(&self) -> Result<bool, Failure> {
        let draw = u32::from_be_bytes(random_bytes::<4>(&*self.randomness)?);
        Ok(draw < LOST_BELOW)
    }
}

impl ObjectStore for DelayedStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            self.wait().await?;
            add(&self.count.creates, 1);
            add(&self.count.bytes_sent, length(&body));
            let outcome = self.inner.create(name, body).await?;
            if outcome == CreateOutcome::Created && self.lost()? {
                add(&self.count.lost_answers, 1);
                return Ok(CreateOutcome::Unclear);
            }
            Ok(outcome)
        })
    }

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            self.wait().await?;
            add(&self.count.reads, 1);
            let outcome = self.inner.read(name, maximum_bytes).await?;
            if let ReadOutcome::Found(bytes) = &outcome {
                add(&self.count.bytes_received, length(bytes));
            }
            Ok(outcome)
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            self.wait().await?;
            add(&self.count.lists, 1);
            self.inner.list(prefix).await
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async move {
            self.wait().await?;
            add(&self.count.deletes, 1);
            self.inner.delete(name).await
        })
    }
}
