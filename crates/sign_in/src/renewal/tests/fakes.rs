//! A store in memory shared by the servers of a test, and a provider that answers what each
//! test scripts and keeps the requests it was sent.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use ceyx_http_client::OutboundFailure;
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use crate::attempt::{ProviderCalls, ProviderFuture, ProviderReply, ProviderRequest};
use crate::session::tests::read_only_refusal;

/// A store in memory, whose objects another server can create first.
#[derive(Default)]
pub(super) struct MemoryStore(
    Mutex<BTreeMap<String, Vec<u8>>>,
    Mutex<BTreeMap<String, Vec<u8>>>,
    /// The creates still answered before the read-only mode refuses them (ADM-6.6), one more
    /// than their number; 0 outside the mode.
    AtomicUsize,
);

impl MemoryStore {
    /// Answers `creates` more creates, then refuses every one, as the read-only mode does.
    pub(super) fn read_only_after(&self, creates: usize) {
        self.2.store(creates + 1, Ordering::SeqCst);
    }

    /// Refuses no create any more.
    pub(super) fn writable(&self) {
        self.2.store(0, Ordering::SeqCst);
    }

    /// The names of the objects that start with `prefix`.
    pub(super) fn names(&self, prefix: &str) -> Vec<String> {
        let objects = self.0.lock().unwrap();
        objects
            .keys()
            .filter(|name| name.starts_with(prefix))
            .cloned()
            .collect()
    }

    /// Removes the object `name` and answers its bytes.
    pub(super) fn take(&self, name: &str) -> Vec<u8> {
        self.0.lock().unwrap().remove(name).unwrap()
    }

    /// Lets another server create the object `name` with `bytes` first: a create of that name
    /// stores it and answers that it exists.
    pub(super) fn taken_first(&self, name: &str, bytes: Vec<u8>) {
        self.1.lock().unwrap().insert(name.to_owned(), bytes);
    }
}

impl ObjectStore for MemoryStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            match self.2.load(Ordering::SeqCst) {
                0 => {}
                1 => return Err(read_only_refusal()),
                left => self.2.store(left - 1, Ordering::SeqCst),
            }
            let mut objects = self.0.lock().unwrap();
            if let Some(taken) = self.1.lock().unwrap().remove(name.as_str()) {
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
            let objects = self.0.lock().unwrap();
            Ok(objects
                .get(name.as_str())
                .cloned()
                .map_or(ReadOutcome::Absent, ReadOutcome::Found))
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            Ok(self
                .names(prefix)
                .iter()
                .map(|name| ObjectName::new(name).unwrap())
                .collect())
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async move {
            self.0.lock().unwrap().remove(name.as_str());
            Ok(())
        })
    }
}

/// An answer the provider gives: a status and a body, or no answer.
pub(super) type Scripted = Result<(u16, String), OutboundFailure>;

/// A provider that gives the scripted answers in order, and no answer once they are used.
#[derive(Default)]
pub(super) struct ScriptedProvider {
    /// The answers still to give.
    answers: Mutex<VecDeque<Scripted>>,
    /// The requests sent, in order.
    requests: Mutex<Vec<ProviderRequest>>,
}

impl ScriptedProvider {
    /// A provider that gives `answers`, in order.
    pub(super) fn answering(answers: Vec<Scripted>) -> Self {
        Self {
            answers: Mutex::new(answers.into()),
            requests: Mutex::default(),
        }
    }

    /// The requests sent, in order.
    pub(super) fn requests(&self) -> Vec<ProviderRequest> {
        self.requests.lock().unwrap().clone()
    }

    /// The bodies of the requests sent, as text, in order.
    pub(super) fn bodies(&self) -> Vec<String> {
        self.requests()
            .iter()
            .map(|request| String::from_utf8(request.body.clone()).unwrap())
            .collect()
    }
}

impl ProviderCalls for ScriptedProvider {
    fn call(&self, request: ProviderRequest) -> ProviderFuture<'_> {
        self.requests.lock().unwrap().push(request);
        let answer = self
            .answers
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or(Err(OutboundFailure::Unreachable));
        Box::pin(async move {
            Ok(answer.map(|(status, body)| ProviderReply {
                status,
                body: body.into_bytes(),
            }))
        })
    }
}
