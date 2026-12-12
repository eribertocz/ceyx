//! A store in memory that counts the writes it is asked for, lists in the order a test chooses
//! and fails the delete a test names.

use std::collections::BTreeMap;
use std::sync::Mutex;

use ceyx_contracts::error::{ErrorCode, Failure};

use crate::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture, unavailable};

/// The order in which the store lists names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::check) enum ListOrder {
    /// Sorted, as most stores list.
    Sorted,
    /// Reversed (STO-3.6).
    Reversed,
}

/// The objects and the counts of a [`MemoryStore`].
struct State {
    /// The objects, by name.
    objects: BTreeMap<String, Vec<u8>>,
    /// The order of a list.
    order: ListOrder,
    /// The number of creates since the counts were last taken.
    creates: usize,
    /// The names deleted, in order, since they were last taken.
    deletes: Vec<String>,
    /// The number of deletes asked for, failed ones included.
    delete_attempts: usize,
    /// The number of the delete, counted as `delete_attempts`, that fails with
    /// `CYX_STO_UNAVAILABLE`.
    failing_delete: Option<usize>,
}

/// A store in memory.
pub(in crate::check) struct MemoryStore(Mutex<State>);

impl MemoryStore {
    /// An empty store that lists in `order`.
    pub(super) fn new(order: ListOrder) -> Self {
        Self(Mutex::new(State {
            objects: BTreeMap::new(),
            order,
            creates: 0,
            deletes: Vec::new(),
            delete_attempts: 0,
            failing_delete: None,
        }))
    }

    /// Lists in `order` from now on.
    pub(super) fn list_in(&self, order: ListOrder) {
        self.0.lock().unwrap().order = order;
    }

    /// Makes the delete numbered `number`, from 1 counted from now, fail.
    pub(super) fn fail_delete(&self, number: usize) {
        let mut state = self.0.lock().unwrap();
        state.failing_delete = Some(state.delete_attempts + number);
    }

    /// The bytes of `name`, which must exist.
    pub(super) fn bytes(&self, name: &str) -> Vec<u8> {
        self.0.lock().unwrap().objects[name].clone()
    }

    /// Stores `bytes` under `name`, as a change no writer of the test made.
    pub(super) fn put(&self, name: &str, bytes: Vec<u8>) {
        self.0
            .lock()
            .unwrap()
            .objects
            .insert(name.to_owned(), bytes);
    }

    /// Removes `name`, as a copy that missed it.
    pub(super) fn remove(&self, name: &str) {
        self.0.lock().unwrap().objects.remove(name);
    }

    /// The names of every object, sorted.
    pub(super) fn names(&self) -> Vec<String> {
        self.0.lock().unwrap().objects.keys().cloned().collect()
    }

    /// The creates and the deletes since the last call, then forgets them.
    pub(super) fn take_writes(&self) -> (usize, Vec<String>) {
        let mut state = self.0.lock().unwrap();
        let creates = std::mem::take(&mut state.creates);
        let deletes = std::mem::take(&mut state.deletes);
        (creates, deletes)
    }
}

impl ObjectStore for MemoryStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let mut state = self.0.lock().unwrap();
            state.creates += 1;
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
            let mut names: Vec<ObjectName> = state
                .objects
                .keys()
                .filter(|name| name.starts_with(prefix))
                .map(|name| ObjectName::new(name).unwrap())
                .collect();
            if state.order == ListOrder::Reversed {
                names.reverse();
            }
            Ok(names)
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async move {
            let mut state = self.0.lock().unwrap();
            state.delete_attempts += 1;
            if state.failing_delete == Some(state.delete_attempts) {
                return Err(unavailable());
            }
            state.deletes.push(name.as_str().to_owned());
            state.objects.remove(name.as_str());
            Ok(())
        })
    }
}
