//! The objects of an archive, held in memory and read as a store, so that a cut and an archive
//! are checked by the same reads as a store (STO-3.1, STO-3.7).

use std::collections::BTreeMap;

use ceyx_archive::Entry;
use ceyx_contracts::error::Failure;

use crate::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture, corrupt};

/// The objects of an archive, by name: sorted (STO-3.6). Read only: a create or a delete is a
/// defect of the caller.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ArchiveObjects(BTreeMap<ObjectName, Vec<u8>>);

impl ArchiveObjects {
    /// Holds `bytes` under `name`.
    pub(super) fn insert(&mut self, name: ObjectName, bytes: Vec<u8>) {
        self.0.insert(name, bytes);
    }

    /// The bytes of `name`, when held.
    pub(super) fn bytes(&self, name: &ObjectName) -> Option<&[u8]> {
        self.0.get(name).map(Vec::as_slice)
    }

    /// Every object as an entry of an archive, in the order of the names, without a copy of them.
    pub(super) fn into_entries(self) -> Vec<Entry> {
        self.0
            .into_iter()
            .map(|(name, bytes)| Entry {
                name: name.as_str().to_owned(),
                bytes,
            })
            .collect()
    }

    /// Every object as an entry of an archive, in the order of the names (STO-11.16).
    pub(super) fn entries(&self) -> Vec<Entry> {
        self.0
            .iter()
            .map(|(name, bytes)| Entry {
                name: name.as_str().to_owned(),
                bytes: bytes.clone(),
            })
            .collect()
    }
}

impl ObjectStore for ArchiveObjects {
    fn create<'a>(&'a self, _: &'a ObjectName, _: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async { Err(Failure::internal()) })
    }

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            match self.0.get(name) {
                None => Ok(ReadOutcome::Absent),
                Some(bytes) if u64::try_from(bytes.len()).map_or(true, |n| n > maximum_bytes) => {
                    Err(corrupt())
                }
                Some(bytes) => Ok(ReadOutcome::Found(bytes.clone())),
            }
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            Ok(self
                .0
                .keys()
                .filter(|name| name.as_str().starts_with(prefix))
                .cloned()
                .collect())
        })
    }

    fn delete<'a>(&'a self, _: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async { Err(Failure::internal()) })
    }
}
