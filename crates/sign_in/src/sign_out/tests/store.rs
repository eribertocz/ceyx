//! A store in memory for the tests, whose reads a test can make fail, and whose objects another
//! server can create first.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

/// A store in memory: its objects, by name.
#[derive(Default)]
pub(super) struct MemoryStore {
    /// The objects, by name.
    objects: Mutex<BTreeMap<String, Vec<u8>>>,
    /// The objects another server creates just before this store is asked to create one of
    /// the same name.
    taken: Mutex<BTreeMap<String, Vec<u8>>>,
    /// Whether its reads and lists fail.
    reads_fail: AtomicBool,
}

impl MemoryStore {
    /// The names of every object.
    pub(super) fn names(&self) -> Vec<String> {
        self.objects.lock().unwrap().keys().cloned().collect()
    }

    /// Removes the object `name` and answers its bytes.
    pub(super) fn take(&self, name: &str) -> Vec<u8> {
        self.objects.lock().unwrap().remove(name).unwrap()
    }

    /// Lets another server create the object `name` with `bytes` first: a create of that name
    /// stores it and answers that it exists.
    pub(super) fn taken_first(&self, name: &str, bytes: Vec<u8>) {
        self.taken.lock().unwrap().insert(name.to_owned(), bytes);
    }

    /// Fails every read and list while `failing`.
    pub(super) fn fail_reads(&self, failing: bool) {
        self.reads_fail.store(failing, Ordering::SeqCst);
    }

    /// The failure the store answers when a test makes it fail.
    pub(super) fn failure() -> Failure {
        Failure::new(ErrorCode::STO_CORRUPT)
    }

    /// Whether reads fail.
    fn reads_fail(&self) -> bool {
        self.reads_fail.load(Ordering::SeqCst)
    }
}

impl ObjectStore for MemoryStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let mut objects = self.objects.lock().unwrap();
            if let Some(taken) = self.taken.lock().unwrap().remove(name.as_str()) {
                objects.insert(name.as_str().to_owned(), taken);
            }
            if objects.contains_key(name.as_str()) {
                return Ok(CreateOutcome::Exists);
            }
            objects.insert(name.as_str().to_owned(), body);
            Ok(CreateOutcome::Created)
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, _: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            if self.reads_fail() {
                return Err(Self::failure());
            }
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
            if self.reads_fail() {
                return Err(Self::failure());
            }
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
            self.objects.lock().unwrap().remove(name.as_str());
            Ok(())
        })
    }
}
