//! A store in memory, after the memory store of the check's tests, that records every call it
//! is asked for: its kind and its name or prefix (STO-10.2).

use std::collections::BTreeMap;
use std::sync::Mutex;

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

/// The kind of a call to the store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallKind {
    /// A create.
    Create,
    /// A read.
    Read,
    /// A list.
    List,
    /// A delete.
    Delete,
}

/// One call to the store: its kind, and the name or, for a list, the prefix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// The kind of the call.
    pub kind: CallKind,
    /// The name, or the prefix of a list.
    pub name: String,
}

/// The objects and the calls of a [`RecordingStore`].
#[derive(Default)]
struct State {
    /// The objects, by name.
    objects: BTreeMap<String, Vec<u8>>,
    /// Every call, in order.
    calls: Vec<Call>,
}

/// A store in memory that records every call.
#[derive(Default)]
pub struct RecordingStore(Mutex<State>);

impl RecordingStore {
    /// Every call so far, in order.
    pub fn calls(&self) -> Vec<Call> {
        self.0.lock().unwrap().calls.clone()
    }

    /// Records a call of `kind` on `name`.
    fn record(state: &mut State, kind: CallKind, name: &str) {
        state.calls.push(Call {
            kind,
            name: name.to_owned(),
        });
    }
}

impl ObjectStore for RecordingStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let mut state = self.0.lock().unwrap();
            Self::record(&mut state, CallKind::Create, name.as_str());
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
            Self::record(&mut state, CallKind::Read, name.as_str());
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
            Self::record(&mut state, CallKind::List, prefix);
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
            let mut state = self.0.lock().unwrap();
            Self::record(&mut state, CallKind::Delete, name.as_str());
            state.objects.remove(name.as_str());
            Ok(())
        })
    }
}
