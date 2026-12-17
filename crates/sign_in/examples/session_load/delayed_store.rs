//! The store of one server as the measurement uses it: the delay of STO-12.1 before every
//! request, and the count of every request by kind (STO-12.14).

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::error::Failure;
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use crate::delay::draw_delay;

/// The requests of one server by kind.
#[derive(Debug, Default)]
struct RequestCount {
    /// The requests "create".
    creates: AtomicU64,
    /// The requests "read".
    reads: AtomicU64,
    /// The requests "list".
    lists: AtomicU64,
    /// The requests "delete".
    deletes: AtomicU64,
}

/// What the count of a server holds at one moment, or the requests between two moments.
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
}

impl Requests {
    /// The requests of every kind.
    pub(crate) const fn total(&self) -> u64 {
        self.creates + self.reads + self.lists + self.deletes
    }

    /// The requests that only read: "read" and "list".
    pub(crate) const fn reading(&self) -> u64 {
        self.reads + self.lists
    }

    /// The requests made after `earlier`, a count taken before this one.
    pub(crate) const fn since(&self, earlier: &Self) -> Self {
        Self {
            creates: self.creates.saturating_sub(earlier.creates),
            reads: self.reads.saturating_sub(earlier.reads),
            lists: self.lists.saturating_sub(earlier.lists),
            deletes: self.deletes.saturating_sub(earlier.deletes),
        }
    }
}

/// Adds one to `counter`.
fn count(counter: &AtomicU64) {
    counter.fetch_add(1, Ordering::SeqCst);
}

/// A server's store with the delay of STO-12.1: every request waits a drawn delay first, with
/// [`Clock::sleep`], and is counted.
pub(crate) struct DelayedStore {
    /// The server's store.
    inner: Arc<dyn ObjectStore>,
    /// The clock that waits.
    clock: Arc<dyn Clock>,
    /// The randomness of the delays.
    randomness: Arc<dyn Randomness>,
    /// The requests of the server.
    count: RequestCount,
}

impl DelayedStore {
    /// The store of a server on `inner`, with `clock` and `randomness`.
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

    /// The requests of the server so far.
    pub(crate) fn requests(&self) -> Requests {
        Requests {
            creates: self.count.creates.load(Ordering::SeqCst),
            reads: self.count.reads.load(Ordering::SeqCst),
            lists: self.count.lists.load(Ordering::SeqCst),
            deletes: self.count.deletes.load(Ordering::SeqCst),
        }
    }

    /// Waits the delay of one request.
    async fn wait(&self) -> Result<(), Failure> {
        let delay = draw_delay(&*self.randomness)?;
        self.clock.sleep(delay).await;
        Ok(())
    }
}

impl ObjectStore for DelayedStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            self.wait().await?;
            count(&self.count.creates);
            self.inner.create(name, body).await
        })
    }

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            self.wait().await?;
            count(&self.count.reads);
            self.inner.read(name, maximum_bytes).await
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            self.wait().await?;
            count(&self.count.lists);
            self.inner.list(prefix).await
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async move {
            self.wait().await?;
            count(&self.count.deletes);
            self.inner.delete(name).await
        })
    }
}
