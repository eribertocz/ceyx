//! A store in memory, a provider that answers what each test scripts, and a collector of the
//! log events.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex};

use ceyx_http_client::OutboundFailure;
use ceyx_sign_in::attempt::{ProviderCalls, ProviderFuture, ProviderReply, ProviderRequest};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

/// A store in memory.
#[derive(Default)]
pub(super) struct MemoryStore(Mutex<BTreeMap<String, Vec<u8>>>);

impl MemoryStore {
    /// The names of every object, sorted.
    pub(super) fn names(&self) -> Vec<String> {
        self.0.lock().unwrap().keys().cloned().collect()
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

    fn read<'a>(&'a self, name: &'a ObjectName, _: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            Ok(self
                .0
                .lock()
                .unwrap()
                .get(name.as_str())
                .cloned()
                .map_or(ReadOutcome::Absent, ReadOutcome::Found))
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

/// A provider that answers each address as the test scripts, and fails every other call.
#[derive(Default)]
pub(super) struct FakeProvider {
    /// The status and body answered for each address, without its query.
    answers: Mutex<BTreeMap<String, (u16, String)>>,
    /// The addresses of the calls received, in order.
    calls: Mutex<Vec<String>>,
}

impl FakeProvider {
    /// Answers `status` and `body` to every call to `address`.
    pub(super) fn answer(&self, address: &str, status: u16, body: &str) {
        let answer = (status, body.to_owned());
        self.answers
            .lock()
            .unwrap()
            .insert(address.to_owned(), answer);
    }

    /// The addresses of the calls received, in order.
    pub(super) fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }
}

impl ProviderCalls for FakeProvider {
    fn call(&self, request: ProviderRequest) -> ProviderFuture<'_> {
        Box::pin(async move {
            let address = request.address.split('?').next().unwrap().to_owned();
            self.calls.lock().unwrap().push(address.clone());
            Ok(match self.answers.lock().unwrap().get(&address) {
                Some((status, body)) => Ok(ProviderReply {
                    status: *status,
                    body: body.clone().into_bytes(),
                }),
                None => Err(OutboundFailure::Unreachable),
            })
        })
    }
}

/// The fields of each log event, in order, as names and texts.
pub(super) type Events = Arc<Mutex<Vec<Vec<(String, String)>>>>;

/// A subscriber that keeps the fields of every event.
pub(super) struct Collector(pub(super) Events);

/// Reads the fields of one event as texts.
struct Fields<'a>(&'a mut Vec<(String, String)>);

impl Visit for Fields<'_> {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.0.push((field.name().to_owned(), value.to_owned()));
    }

    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        self.0.push((field.name().to_owned(), format!("{value:?}")));
    }
}

impl Subscriber for Collector {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut fields = vec![("level".to_owned(), event.metadata().level().to_string())];
        event.record(&mut Fields(&mut fields));
        self.0.lock().unwrap().push(fields);
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

/// The refusals without a session counted (CON-15.9).
#[derive(Default)]
pub(super) struct CountedRefusals(
    pub(super) std::sync::atomic::AtomicUsize,
    /// The outcome of each sign-in counted (ADM-6.11).
    pub(super) std::sync::Mutex<Vec<&'static str>>,
);

impl CountedRefusals {
    /// How many were counted.
    pub(super) fn count(&self) -> usize {
        self.0.load(std::sync::atomic::Ordering::SeqCst)
    }
}

impl crate::sign_in::RefusalCount for CountedRefusals {
    fn signed_in(&self, outcome: ceyx_telemetry::Outcome) {
        self.1.lock().unwrap().push(outcome.name());
    }

    fn refused(&self) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
}
