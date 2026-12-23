//! A store read as if its damaged objects were absent, so that one of them breaks the chain it
//! is in and nothing else: the reading of the rest goes on (ADM-7.15).

use std::collections::BTreeSet;

use ceyx_contracts::error::Failure;
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

/// The store of the command without its damaged objects; it writes nothing.
pub(super) struct Readable<'a> {
    /// The store.
    pub(super) store: &'a dyn ObjectStore,
    /// The names of the damaged objects.
    pub(super) damaged: BTreeSet<ObjectName>,
}

impl ObjectStore for Readable<'_> {
    fn create<'a>(&'a self, _: &'a ObjectName, _: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(std::future::ready(Err(Failure::internal())))
    }

    fn read<'a>(&'a self, name: &'a ObjectName, most: u64) -> StoreFuture<'a, ReadOutcome> {
        if self.damaged.contains(name) {
            return Box::pin(std::future::ready(Ok(ReadOutcome::Absent)));
        }
        self.store.read(name, most)
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            let mut names = self.store.list(prefix).await?;
            names.retain(|name| !self.damaged.contains(name));
            Ok(names)
        })
    }

    fn delete<'a>(&'a self, _: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(std::future::ready(Err(Failure::internal())))
    }
}
