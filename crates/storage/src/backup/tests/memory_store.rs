//! A store in memory that counts what it is asked for, fails the read a test names, lets a
//! writer add objects at the read a test names, and answers creates as a test chooses.

use std::collections::BTreeMap;
use std::sync::Mutex;

use ceyx_contracts::error::{ErrorCode, Failure};

use crate::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture, unavailable};

/// Objects that appear at once, by name.
type Objects = Vec<(String, Vec<u8>)>;

/// The objects and the counts of a [`MemoryStore`].
#[derive(Default)]
struct State {
    /// The objects, by name.
    objects: BTreeMap<String, Vec<u8>>,
    /// The reads asked for.
    reads: usize,
    /// The lists asked for.
    lists: usize,
    /// The creates asked for.
    creates: usize,
    /// The number of the read, counted as `reads`, that fails with `CYX_STO_UNAVAILABLE`.
    failing_read: Option<usize>,
    /// The number of the read before which the objects given with it appear.
    arriving: Option<(usize, Objects)>,
    /// The answer of every create, instead of writing, when set.
    create_answer: Option<CreateOutcome>,
}

/// A store in memory.
#[derive(Default)]
pub(in crate::backup) struct MemoryStore(Mutex<State>);

impl MemoryStore {
    /// The bytes of `name`, which must exist.
    pub(super) fn bytes(&self, name: &str) -> Vec<u8> {
        self.0.lock().unwrap().objects[name].clone()
    }

    /// Stores `bytes` under `name`, as no writer of the test.
    pub(super) fn put(&self, name: &str, bytes: Vec<u8>) {
        let mut state = self.0.lock().unwrap();
        state.objects.insert(name.to_owned(), bytes);
    }

    /// Removes `name`.
    pub(super) fn remove(&self, name: &str) -> Vec<u8> {
        self.0.lock().unwrap().objects.remove(name).unwrap()
    }

    /// The names of every object, sorted.
    pub(super) fn names(&self) -> Vec<String> {
        self.0.lock().unwrap().objects.keys().cloned().collect()
    }

    /// The reads, lists and creates asked for so far.
    pub(super) fn counts(&self) -> (usize, usize, usize) {
        let state = self.0.lock().unwrap();
        (state.reads, state.lists, state.creates)
    }

    /// Makes the read numbered `number`, from 1 counted from now, fail.
    pub(super) fn fail_read(&self, number: usize) {
        let mut state = self.0.lock().unwrap();
        state.failing_read = Some(state.reads + number);
    }

    /// Makes `objects` appear just before the read numbered `number`, from 1 counted from now.
    pub(super) fn arrive_at_read(&self, number: usize, objects: Objects) {
        let mut state = self.0.lock().unwrap();
        state.arriving = Some((state.reads + number, objects));
    }

    /// Answers every create with `answer` from now on, writing nothing.
    pub(super) fn answer_creates(&self, answer: CreateOutcome) {
        self.0.lock().unwrap().create_answer = Some(answer);
    }
}

impl ObjectStore for MemoryStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let mut state = self.0.lock().unwrap();
            state.creates += 1;
            if let Some(answer) = state.create_answer {
                return Ok(answer);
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
            let mut state = self.0.lock().unwrap();
            state.reads += 1;
            if state.failing_read == Some(state.reads) {
                return Err(unavailable());
            }
            if state
                .arriving
                .as_ref()
                .is_some_and(|(at, _)| *at == state.reads)
            {
                let (_, objects) = state.arriving.take().unwrap();
                state.objects.extend(objects);
            }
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
            let mut state = self.0.lock().unwrap();
            state.lists += 1;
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
