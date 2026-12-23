//! A store that remembers the object it was last asked for, so that the failure of a cleaning
//! turn is printed with its name (ADM-7.16).

use std::sync::{Mutex, PoisonError};

use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

/// The store of the command, and the object it was last asked for.
pub(super) struct Witnessed<'a> {
    /// The store.
    store: &'a dyn ObjectStore,
    /// The object of the last operation; none after a list.
    last: Mutex<Option<ObjectName>>,
}

impl<'a> Witnessed<'a> {
    /// `store`, asked for nothing yet.
    pub(super) const fn new(store: &'a dyn ObjectStore) -> Self {
        Self {
            store,
            last: Mutex::new(None),
        }
    }

    /// The object of the last operation, if it had one.
    pub(super) fn last(&self) -> Option<ObjectName> {
        self.last
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Notes that `name` is asked for.
    fn note(&self, name: Option<&ObjectName>) {
        *self.last.lock().unwrap_or_else(PoisonError::into_inner) = name.cloned();
    }
}

impl ObjectStore for Witnessed<'_> {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        self.note(Some(name));
        self.store.create(name, body)
    }

    fn read<'a>(&'a self, name: &'a ObjectName, most: u64) -> StoreFuture<'a, ReadOutcome> {
        self.note(Some(name));
        self.store.read(name, most)
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        self.note(None);
        self.store.list(prefix)
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.note(Some(name));
        self.store.delete(name)
    }
}
