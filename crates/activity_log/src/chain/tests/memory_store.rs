//! A store in memory, with creates a test makes fail.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

/// The objects and the failing names of a [`MemoryStore`].
#[derive(Default)]
struct State {
    /// The objects, by name.
    objects: BTreeMap<String, Vec<u8>>,
    /// The names whose next create fails, once each.
    failing: BTreeSet<String>,
}

/// A store in memory.
#[derive(Default)]
pub(super) struct MemoryStore(Mutex<State>);

impl MemoryStore {
    /// Makes the next create of `name` fail with `CYX_STO_UNAVAILABLE`, writing nothing.
    pub(super) fn fail_next_create_of(&self, name: &str) {
        self.0.lock().unwrap().failing.insert(name.to_owned());
    }

    /// The names of every object.
    pub(super) fn names(&self) -> Vec<String> {
        self.0.lock().unwrap().objects.keys().cloned().collect()
    }
}

impl ObjectStore for MemoryStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let mut state = self.0.lock().unwrap();
            if state.failing.remove(name.as_str()) {
                return unavailable();
            }
            if state.objects.contains_key(name.as_str()) {
                return Ok(CreateOutcome::Exists);
            }
            state.objects.insert(name.as_str().to_owned(), body);
            Ok(CreateOutcome::Created)
        })
    }

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            let state = self.0.lock().unwrap();
            match state.objects.get(name.as_str()) {
                None => Ok(ReadOutcome::Absent),
                Some(bytes) if u64::try_from(bytes.len()).unwrap() > maximum_bytes => {
                    Err(Failure::new(ErrorCode::STO_CORRUPT))
                }
                Some(bytes) => Ok(ReadOutcome::Found(bytes.clone())),
            }
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            let state = self.0.lock().unwrap();
            Ok(state
                .objects
                .keys()
                .filter(|name| name.starts_with(prefix))
                .map(|name| ObjectName::new(name).unwrap())
                .collect())
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async move {
            self.0.lock().unwrap().objects.remove(name.as_str());
            Ok(())
        })
    }
}

/// `CYX_STO_UNAVAILABLE`, with the wait of STO-4.16.
fn unavailable() -> Result<CreateOutcome, Failure> {
    let wait = RetryAfterSeconds::new(5).unwrap();
    Err(Failure::retry_after(
        RetryAfterErrorCode::STO_UNAVAILABLE,
        wait,
    ))
}
