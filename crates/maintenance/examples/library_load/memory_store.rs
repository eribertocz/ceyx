//! A store in memory: where the data of a run is written through the acts of the library, before
//! it is copied to the object store that is measured (STO-12.21).

use std::collections::BTreeMap;
use std::ops::Bound;
use std::sync::{Mutex, MutexGuard};

use ceyx_contracts::error::Failure;
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

/// The objects, by name.
#[derive(Default)]
pub(crate) struct MemoryStore(Mutex<BTreeMap<String, Vec<u8>>>);

impl MemoryStore {
    /// The objects, locked.
    fn objects(&self) -> Result<MutexGuard<'_, BTreeMap<String, Vec<u8>>>, Failure> {
        self.0.lock().map_err(|_| Failure::internal())
    }

    /// A store of `objects`.
    pub(crate) const fn of(objects: BTreeMap<String, Vec<u8>>) -> Self {
        Self(Mutex::new(objects))
    }

    /// Takes every object out, in byte order of name.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock is broken.
    pub(crate) fn take(&self) -> Result<BTreeMap<String, Vec<u8>>, Failure> {
        Ok(std::mem::take(&mut *self.objects()?))
    }

    /// A store of the same objects.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock is broken.
    pub(crate) fn copy(&self) -> Result<Self, Failure> {
        Ok(Self(Mutex::new(self.objects()?.clone())))
    }
}

impl ObjectStore for MemoryStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let mut objects = self.objects()?;
            if objects.contains_key(name.as_str()) {
                return Ok(CreateOutcome::Exists);
            }
            objects.insert(name.as_str().to_owned(), body);
            Ok(CreateOutcome::Created)
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, _: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            Ok(self
                .objects()?
                .get(name.as_str())
                .map_or(ReadOutcome::Absent, |bytes| {
                    ReadOutcome::Found(bytes.clone())
                }))
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            self.objects()?
                .range::<str, _>((Bound::Included(prefix), Bound::Unbounded))
                .take_while(|(name, _)| name.starts_with(prefix))
                .map(|(name, _)| ObjectName::new(name))
                .collect()
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async move {
            self.objects()?.remove(name.as_str());
            Ok(())
        })
    }
}
