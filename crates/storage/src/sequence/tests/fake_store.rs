//! A store in memory that answers what a test scripts and counts what it is asked.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Mutex;

use ceyx_contracts::error::{ErrorCode, Failure};

use crate::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

/// How the store answers one create.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ScriptedCreate {
    /// Writes the object and answers "unclear".
    WriteThenUnclear,
    /// Writes the object and answers "exists".
    WriteThenExists,
    /// Writes nothing and answers "unclear".
    UnclearWithoutWrite,
}

/// The objects, the scripts and the counts of a [`FakeStore`].
#[derive(Default)]
struct State {
    /// The objects, by name.
    objects: BTreeMap<String, Vec<u8>>,
    /// The answers of the next creates; a create without a script is answered as a store does.
    creates: VecDeque<ScriptedCreate>,
    /// The names listed instead of the objects, in this order, when set.
    listed: Option<Vec<String>>,
    /// The bodies of every create, in order.
    sent: Vec<Vec<u8>>,
    /// The names of every read, in order.
    reads: Vec<String>,
    /// The number of lists.
    lists: usize,
}

/// A store in memory. It lists the names of a prefix in reverse order unless a test sets the
/// list (STO-3.6).
#[derive(Default)]
pub(super) struct FakeStore(Mutex<State>);

impl FakeStore {
    /// Answers the next creates as `script` says.
    pub(super) fn script(&self, script: &[ScriptedCreate]) {
        self.0.lock().unwrap().creates.extend(script);
    }

    /// Lists `names` from now on, in this order, whatever is stored.
    pub(super) fn list_instead(&self, names: Vec<String>) {
        self.0.lock().unwrap().listed = Some(names);
    }

    /// Stores `bytes` under `name`, as an alteration or a step no writer of the test made.
    pub(super) fn put(&self, name: &str, bytes: Vec<u8>) {
        self.0
            .lock()
            .unwrap()
            .objects
            .insert(name.to_owned(), bytes);
    }

    /// The names of every object.
    pub(super) fn names(&self) -> Vec<String> {
        self.0.lock().unwrap().objects.keys().cloned().collect()
    }

    /// The bodies sent by every create since the last call, then forgets them.
    pub(super) fn take_sent(&self) -> Vec<Vec<u8>> {
        std::mem::take(&mut self.0.lock().unwrap().sent)
    }

    /// The names read since the last call, then forgets them.
    pub(super) fn take_reads(&self) -> Vec<String> {
        std::mem::take(&mut self.0.lock().unwrap().reads)
    }

    /// The number of lists since the last call, then forgets it.
    pub(super) fn take_lists(&self) -> usize {
        std::mem::take(&mut self.0.lock().unwrap().lists)
    }
}

impl ObjectStore for FakeStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let mut state = self.0.lock().unwrap();
            state.sent.push(body.clone());
            let scripted = state.creates.pop_front();
            let exists = state.objects.contains_key(name.as_str());
            if scripted != Some(ScriptedCreate::UnclearWithoutWrite) && !exists {
                state.objects.insert(name.as_str().to_owned(), body);
            }
            Ok(match scripted {
                Some(ScriptedCreate::WriteThenExists) => CreateOutcome::Exists,
                Some(_) => CreateOutcome::Unclear,
                None if exists => CreateOutcome::Exists,
                None => CreateOutcome::Created,
            })
        })
    }

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            let mut state = self.0.lock().unwrap();
            state.reads.push(name.as_str().to_owned());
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
            let names = state.listed.clone().unwrap_or_else(|| {
                let mut stored: Vec<String> = state.objects.keys().cloned().collect();
                stored.reverse();
                stored
            });
            Ok(names
                .iter()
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
