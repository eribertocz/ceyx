//! A store that counts the requests it receives.

use std::sync::atomic::{AtomicU64, Ordering};

use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

/// A store and the requests it received.
pub(crate) struct CountedStore {
    /// The store.
    inner: &'static dyn ObjectStore,
    /// The requests so far.
    requests: AtomicU64,
}

impl CountedStore {
    /// `inner`, counted from now.
    pub(crate) const fn new(inner: &'static dyn ObjectStore) -> Self {
        Self {
            inner,
            requests: AtomicU64::new(0),
        }
    }

    /// The requests so far.
    pub(crate) fn requests(&self) -> u64 {
        self.requests.load(Ordering::SeqCst)
    }

    /// The store, with one more request counted.
    fn asked(&self) -> &'static dyn ObjectStore {
        self.requests.fetch_add(1, Ordering::SeqCst);
        self.inner
    }
}

impl ObjectStore for CountedStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        self.asked().create(name, body)
    }

    fn read<'a>(&'a self, name: &'a ObjectName, most: u64) -> StoreFuture<'a, ReadOutcome> {
        self.asked().read(name, most)
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        self.asked().list(prefix)
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.asked().delete(name)
    }
}
