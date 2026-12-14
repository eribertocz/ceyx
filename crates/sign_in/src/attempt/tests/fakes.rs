//! A store in memory and a provider that answers what each test scripts.

use std::collections::BTreeMap;
use std::sync::Mutex;

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_client::OutboundFailure;
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use crate::attempt::{ProviderCalls, ProviderFuture, ProviderReply, ProviderRequest};

/// A store in memory.
#[derive(Default)]
pub(super) struct MemoryStore(Mutex<BTreeMap<String, Vec<u8>>>);

impl MemoryStore {
    /// The names of every object, sorted.
    pub(super) fn names(&self) -> Vec<String> {
        self.0.lock().unwrap().keys().cloned().collect()
    }

    /// Every object, by name.
    pub(super) fn objects(&self) -> BTreeMap<String, Vec<u8>> {
        self.0.lock().unwrap().clone()
    }
}

impl ObjectStore for MemoryStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let mut objects = self.0.lock().unwrap();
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
            match self.0.lock().unwrap().get(name.as_str()) {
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
            Ok(self
                .0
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
            self.0.lock().unwrap().remove(name.as_str());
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
