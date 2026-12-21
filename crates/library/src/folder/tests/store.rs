//! A store in memory, which can be made unavailable after a number of operations.

use std::collections::BTreeMap;
use std::sync::Mutex;

use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

/// A store in memory.
#[derive(Default)]
pub(crate) struct MemoryStore {
    /// The objects, by name.
    objects: Mutex<BTreeMap<String, Vec<u8>>>,
    /// How many operations remain before the store is unavailable; `None` for no end.
    budget: Mutex<Option<usize>>,
}

impl MemoryStore {
    /// How many objects are named under `prefix`.
    pub(crate) fn count(&self, prefix: &str) -> usize {
        self.objects
            .lock()
            .unwrap()
            .keys()
            .filter(|name| name.starts_with(prefix))
            .count()
    }

    /// Makes the store unavailable after `operations` more operations, or never with `None`.
    pub(crate) fn fail_after(&self, operations: Option<usize>) {
        *self.budget.lock().unwrap() = operations;
    }

    /// Takes one operation of the budget: `CYX_STO_UNAVAILABLE` once it is spent.
    fn spend(&self) -> Result<(), Failure> {
        let mut budget = self.budget.lock().unwrap();
        match budget.as_mut() {
            Some(0) => Err(Failure::retry_after(
                RetryAfterErrorCode::STO_UNAVAILABLE,
                RetryAfterSeconds::new(5).unwrap(),
            )),
            Some(left) => {
                *left -= 1;
                Ok(())
            }
            None => Ok(()),
        }
    }
}

impl ObjectStore for MemoryStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            self.spend()?;
            let mut objects = self.objects.lock().unwrap();
            if objects.contains_key(name.as_str()) {
                return Ok(CreateOutcome::Exists);
            }
            objects.insert(name.as_str().to_owned(), body);
            Ok(CreateOutcome::Created)
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, _: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            self.spend()?;
            Ok(self
                .objects
                .lock()
                .unwrap()
                .get(name.as_str())
                .cloned()
                .map_or(ReadOutcome::Absent, ReadOutcome::Found))
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            self.spend()?;
            Ok(self
                .objects
                .lock()
                .unwrap()
                .keys()
                .filter(|name| name.starts_with(prefix))
                .map(|name| ObjectName::new(name).unwrap())
                .collect())
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async move {
            self.spend()?;
            self.objects.lock().unwrap().remove(name.as_str());
            Ok(())
        })
    }
}
