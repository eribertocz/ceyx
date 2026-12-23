//! The stores of the servers of the measurement, over the object store of the run: an
//! installation of its own under a prefix, and the store as a server uses it, with the delay of
//! STO-12.1 before every request, counted, and cut for STO-12.9.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use crate::delay::draw_delay;

/// The wait of a store that cannot be reached, in seconds (STO-4.16).
const UNREACHABLE_WAIT: u32 = 5;

/// The failure of a store that cannot be reached.
fn unreachable_store() -> Failure {
    RetryAfterSeconds::new(UNREACHABLE_WAIT).map_or_else(Failure::internal, |wait| {
        Failure::retry_after(RetryAfterErrorCode::STO_UNAVAILABLE, wait)
    })
}

/// The objects of `inner` whose names start with a prefix, by the rest of their names: an
/// installation of its own.
pub(crate) struct PrefixStore {
    /// The store of the run.
    inner: Arc<dyn ObjectStore>,
    /// The prefix, which ends in `/`.
    prefix: String,
}

impl PrefixStore {
    /// The installation `name` of `inner`.
    pub(crate) fn new(inner: Arc<dyn ObjectStore>, name: &str) -> Self {
        Self {
            inner,
            prefix: format!("{name}/"),
        }
    }

    /// The name of `name` in the store of the run.
    fn outer(&self, name: &ObjectName) -> Result<ObjectName, Failure> {
        ObjectName::new(&format!("{}{}", self.prefix, name.as_str()))
    }
}

impl ObjectStore for PrefixStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move { self.inner.create(&self.outer(name)?, body).await })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, most: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move { self.inner.read(&self.outer(name)?, most).await })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            let outer = format!("{}{prefix}", self.prefix);
            self.inner
                .list(&outer)
                .await?
                .iter()
                .filter_map(|name| name.as_str().strip_prefix(&self.prefix))
                .map(ObjectName::new)
                .collect()
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async move { self.inner.delete(&self.outer(name)?).await })
    }
}

/// A store as one server uses it: every request waits a drawn delay first and is counted, and
/// none answers while the server is cut from the store.
pub(crate) struct ServerStore {
    /// The installation.
    inner: Arc<dyn ObjectStore>,
    /// The clock that waits.
    clock: &'static dyn Clock,
    /// The randomness of the delays.
    randomness: &'static dyn Randomness,
    /// The requests so far.
    requests: AtomicU64,
    /// Whether the server is cut from the store.
    cut: AtomicBool,
}

impl ServerStore {
    /// The store of a server on `inner`.
    pub(crate) fn new(
        inner: Arc<dyn ObjectStore>,
        clock: &'static dyn Clock,
        randomness: &'static dyn Randomness,
    ) -> Self {
        Self {
            inner,
            clock,
            randomness,
            requests: AtomicU64::new(0),
            cut: AtomicBool::new(false),
        }
    }

    /// The requests of the server so far.
    pub(crate) fn requests(&self) -> u64 {
        self.requests.load(Ordering::SeqCst)
    }

    /// Cuts the server from the store, or joins them again.
    pub(crate) fn cut(&self, cut: bool) {
        self.cut.store(cut, Ordering::SeqCst);
    }

    /// Counts a request and waits its delay.
    async fn wait(&self) -> Result<(), Failure> {
        self.requests.fetch_add(1, Ordering::SeqCst);
        self.clock.sleep(draw_delay(self.randomness)?).await;
        if self.cut.load(Ordering::SeqCst) {
            Err(unreachable_store())
        } else {
            Ok(())
        }
    }
}

impl ObjectStore for ServerStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            self.wait().await?;
            self.inner.create(name, body).await
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, most: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            self.wait().await?;
            self.inner.read(name, most).await
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            self.wait().await?;
            self.inner.list(prefix).await
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async move {
            self.wait().await?;
            self.inner.delete(name).await
        })
    }
}
