//! A store in memory and a provider that answers what each test scripts.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_client::OutboundFailure;
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use crate::attempt::{ProviderCalls, ProviderFuture, ProviderReply, ProviderRequest};

/// A store in memory, whose creates and reads a test can make fail, and whose objects another
/// server can create first.
#[derive(Default)]
pub(super) struct MemoryStore {
    /// The objects, by name.
    objects: Mutex<BTreeMap<String, Vec<u8>>>,
    /// The objects another server creates just before this store is asked to create one of
    /// the same name.
    taken: Mutex<BTreeMap<String, Vec<u8>>>,
    /// Whether its creates fail.
    creates_fail: AtomicBool,
    /// Whether its reads and lists fail.
    reads_fail: AtomicBool,
}

impl MemoryStore {
    /// The names of every object, sorted.
    pub(super) fn names(&self) -> Vec<String> {
        self.objects.lock().unwrap().keys().cloned().collect()
    }

    /// Every object, by name.
    pub(super) fn objects(&self) -> BTreeMap<String, Vec<u8>> {
        self.objects.lock().unwrap().clone()
    }

    /// Lets another server create `objects` first: a create of one of their names stores it
    /// and answers that it exists.
    pub(super) fn taken_first(&self, objects: BTreeMap<String, Vec<u8>>) {
        *self.taken.lock().unwrap() = objects;
    }

    /// Fails every create from now on.
    pub(super) fn fail_creates(&self) {
        self.creates_fail.store(true, Ordering::SeqCst);
    }

    /// Fails every read and list from now on.
    pub(super) fn fail_reads(&self) {
        self.reads_fail.store(true, Ordering::SeqCst);
    }

    /// The failure the store answers when a test makes it fail.
    fn failure() -> Failure {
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
            if self.creates_fail.load(Ordering::SeqCst) {
                return Err(Self::failure());
            }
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

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            if self.reads_fail() {
                return Err(Self::failure());
            }
            match self.objects.lock().unwrap().get(name.as_str()) {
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

/// A provider whose answers each test scripts, by address; an address with no answer left is
/// unreachable.
#[derive(Default)]
pub(super) struct FakeProvider {
    /// The answers left, in order, each for one address.
    answers: Mutex<Vec<(String, Result<ProviderReply, OutboundFailure>)>>,
    /// The requests received, in order.
    requests: Mutex<Vec<ProviderRequest>>,
}

impl FakeProvider {
    /// Answers the next request to `address` with `status` and `body`.
    pub(super) fn answer(&self, address: &str, status: u16, body: &str) {
        let reply = ProviderReply {
            status,
            body: body.as_bytes().to_vec(),
        };
        self.answers
            .lock()
            .unwrap()
            .push((address.to_owned(), Ok(reply)));
    }

    /// Ends the next request to `address` without an answer, as `failure`.
    pub(super) fn fail(&self, address: &str, failure: OutboundFailure) {
        self.answers
            .lock()
            .unwrap()
            .push((address.to_owned(), Err(failure)));
    }

    /// The requests received, in order.
    pub(super) fn requests(&self) -> Vec<ProviderRequest> {
        self.requests.lock().unwrap().clone()
    }
}

impl ProviderCalls for FakeProvider {
    fn call(&self, request: ProviderRequest) -> ProviderFuture<'_> {
        Box::pin(async move {
            let mut answers = self.answers.lock().unwrap();
            let found = answers
                .iter()
                .position(|(address, _)| *address == request.address);
            self.requests.lock().unwrap().push(request);
            Ok(found.map_or(Err(OutboundFailure::Unreachable), |index| {
                answers.remove(index).1
            }))
        })
    }
}
