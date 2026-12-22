//! The store that stops its server at a point of a write (STO-12.23): before one of its
//! requests, or after it, its answer lost. From then on no request answers.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use ceyx_contracts::error::Failure;
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};
use tokio::sync::Notify;

/// A point at which a server stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum StopPoint {
    /// Before the request of this number, from 1.
    Before(usize),
    /// After the request of this number: done in the store, its answer lost.
    After(usize),
    /// After the whole write.
    Done,
}

impl StopPoint {
    /// Every point of a write of `requests` requests.
    pub(crate) fn every(requests: usize) -> Vec<Self> {
        (1..=requests)
            .flat_map(|number| [Self::Before(number), Self::After(number)])
            .chain([Self::Done])
            .collect()
    }
}

/// The store of a server that stops at a point.
pub(crate) struct StoppingStore {
    /// The store.
    inner: Arc<dyn ObjectStore>,
    /// The point.
    point: StopPoint,
    /// Whether the write started: the requests before it are not of the write.
    started: AtomicBool,
    /// The requests of the write so far.
    requests: AtomicUsize,
    /// Tells that the point was reached.
    stopped: Notify,
}

impl StoppingStore {
    /// The store `inner` of a server that stops at `point`.
    pub(crate) fn new(inner: Arc<dyn ObjectStore>, point: StopPoint) -> Self {
        Self {
            inner,
            point,
            started: AtomicBool::new(false),
            requests: AtomicUsize::new(0),
            stopped: Notify::new(),
        }
    }

    /// Tells that the write starts.
    pub(crate) fn start(&self) {
        self.started.store(true, Ordering::SeqCst);
    }

    /// The requests of the write.
    pub(crate) fn requests(&self) -> usize {
        self.requests.load(Ordering::SeqCst)
    }

    /// Waits until the point is reached.
    pub(crate) async fn reached(&self) {
        self.stopped.notified().await;
    }

    /// Makes the request `request`, or stops there.
    async fn run<T>(
        &self,
        request: impl Future<Output = Result<T, Failure>>,
    ) -> Result<T, Failure> {
        if !self.started.load(Ordering::SeqCst) {
            return request.await;
        }
        let number = self.requests.fetch_add(1, Ordering::SeqCst) + 1;
        let (last, does_it) = match self.point {
            StopPoint::Before(last) => (last, false),
            StopPoint::After(last) => (last, true),
            StopPoint::Done => return request.await,
        };
        if number < last {
            return request.await;
        }
        if number == last {
            if does_it {
                // The server stops whatever the store answered.
                let _ = request.await;
            }
            self.stopped.notify_one();
        }
        std::future::pending().await
    }
}

impl ObjectStore for StoppingStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(self.run(self.inner.create(name, body)))
    }

    fn read<'a>(&'a self, name: &'a ObjectName, most: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(self.run(self.inner.read(name, most)))
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(self.run(self.inner.list(prefix)))
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(self.run(self.inner.delete(name)))
    }
}
