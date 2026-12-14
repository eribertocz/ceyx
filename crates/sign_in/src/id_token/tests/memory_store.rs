//! A store in memory whose next creates another server's change of a person's record comes
//! before, and whose creates a test makes fail: the record changed meanwhile, and storage
//! failing (SGN-3.20).

use std::collections::BTreeMap;
use std::sync::Mutex;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::generated::Uuid;
use ceyx_storage::person::{change_person, read_person};
use ceyx_storage::sequence::{SequenceName, StepWriter};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

/// The objects, the changes that come before the next creates, and the creates that fail.
#[derive(Default)]
struct State {
    /// The objects, by name.
    objects: BTreeMap<String, Vec<u8>>,
    /// How many of the next creates another server's change comes before.
    meddling: usize,
    /// Whether every create fails.
    failing: bool,
}

/// A store in memory.
#[derive(Default)]
pub(super) struct MemoryStore(Mutex<State>);

/// The objects of a [`MemoryStore`] as a store of their own, for the server that meddles.
struct Objects<'a>(&'a MemoryStore);

impl MemoryStore {
    /// Makes another server change the record of every person it holds, by setting the
    /// preference `patterns`, before each of the next `creates` creates.
    pub(super) fn meddle_before_next(&self, creates: usize) {
        self.0.lock().unwrap().meddling = creates;
    }

    /// Makes every create fail with `CYX_STO_UNAVAILABLE`, writing nothing.
    pub(super) fn fail_every_create(&self) {
        self.0.lock().unwrap().failing = true;
    }

    /// The names of every object.
    pub(super) fn names(&self) -> Vec<String> {
        self.0.lock().unwrap().objects.keys().cloned().collect()
    }

    /// Whether another server's change comes before this create, counting it.
    fn take_meddling(&self) -> bool {
        let mut state = self.0.lock().unwrap();
        let meddles = state.meddling > 0;
        state.meddling = state.meddling.saturating_sub(1);
        meddles
    }

    /// Another server's change of the record of the sequence of `name`, a step of it,
    /// `people/<name>/<block>/<number>`.
    async fn meddle(&self, name: &ObjectName) {
        let parts: Vec<&str> = name.as_str().split('/').collect();
        let sequence = SequenceName::new(&parts[..2].join("/")).unwrap();
        let objects = Objects(self);
        let held = read_person(&objects, &sequence).await.unwrap();
        let mut record = held.record().unwrap().clone();
        let patterns = !record.preferences.patterns.unwrap_or(false);
        record.preferences.patterns = Some(patterns);
        let clock = ManualClock::new(WallTime::from_unix_nanoseconds(0));
        let randomness = ScriptedRandomness::new((0..=255).cycle().take(4_096).collect());
        let writer = StepWriter {
            store: &objects,
            clock: &clock,
            randomness: &randomness,
            server: Uuid::parse("01938f2a-0000-7000-8000-000000000099").unwrap(),
        };
        change_person(&writer, &sequence, &held, &record)
            .await
            .unwrap();
    }

    /// The create of `body` as `name`, with nothing before it.
    fn create_now(&self, name: &ObjectName, body: Vec<u8>) -> Result<CreateOutcome, Failure> {
        let mut state = self.0.lock().unwrap();
        if state.failing {
            let wait = RetryAfterSeconds::new(5).unwrap();
            return Err(Failure::retry_after(
                RetryAfterErrorCode::STO_UNAVAILABLE,
                wait,
            ));
        }
        if state.objects.contains_key(name.as_str()) {
            return Ok(CreateOutcome::Exists);
        }
        state.objects.insert(name.as_str().to_owned(), body);
        Ok(CreateOutcome::Created)
    }

    /// The object `name`, read.
    fn read_now(&self, name: &ObjectName, maximum_bytes: u64) -> Result<ReadOutcome, Failure> {
        let state = self.0.lock().unwrap();
        match state.objects.get(name.as_str()) {
            None => Ok(ReadOutcome::Absent),
            Some(bytes) if u64::try_from(bytes.len()).unwrap() > maximum_bytes => {
                Err(Failure::new(ErrorCode::STO_CORRUPT))
            }
            Some(bytes) => Ok(ReadOutcome::Found(bytes.clone())),
        }
    }

    /// The names that start with `prefix`.
    fn list_now(&self, prefix: &str) -> Vec<ObjectName> {
        let state = self.0.lock().unwrap();
        state
            .objects
            .keys()
            .filter(|name| name.starts_with(prefix))
            .map(|name| ObjectName::new(name).unwrap())
            .collect()
    }
}

impl ObjectStore for MemoryStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            if self.take_meddling() {
                self.meddle(name).await;
            }
            self.create_now(name, body)
        })
    }

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move { self.read_now(name, maximum_bytes) })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move { Ok(self.list_now(prefix)) })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async move {
            self.0.lock().unwrap().objects.remove(name.as_str());
            Ok(())
        })
    }
}

impl ObjectStore for Objects<'_> {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move { self.0.create_now(name, body) })
    }

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move { self.0.read_now(name, maximum_bytes) })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move { Ok(self.0.list_now(prefix)) })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async move { self.0.delete(name).await })
    }
}
