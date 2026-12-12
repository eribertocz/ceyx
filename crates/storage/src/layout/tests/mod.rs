//! The tests of the layout sequence (STO-11.2, STO-11.15, CON-42.1), with the fake store of the
//! sequences, one file per part: reading, and creating.

mod create;
mod read;

use std::sync::Mutex;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::document::{Node, SafeInteger};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{StepBody, Uuid};

use super::LAYOUT_SEQUENCE;
use crate::sequence::tests::fake_store::FakeStore;
use crate::sequence::{NewStep, SequenceName, Step, StepHolding, StepWriter, WriteOutcome};
use crate::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

/// 2026-12-10T09:00:12.500Z in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_212_500_000_000;

/// The clock and randomness ports and the feed identity of one test server.
pub(super) struct Ports {
    /// The clock.
    clock: ManualClock,
    /// The randomness.
    randomness: ScriptedRandomness,
    /// The feed identity.
    server: Uuid,
}

impl Ports {
    /// The ports of server `seed`.
    pub(super) fn new(seed: u32) -> Self {
        let bytes = (0..20_000_u32)
            .map(|index| u8::try_from((index * 7 + seed * 13) % 251).unwrap())
            .collect();
        Self {
            clock: ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS)),
            randomness: ScriptedRandomness::new(bytes),
            server: Uuid::parse(&format!("01938f2a-0000-7000-8000-{seed:012}")).unwrap(),
        }
    }

    /// The writer of this server on `store`.
    pub(super) fn writer<'a>(&'a self, store: &'a dyn ObjectStore) -> StepWriter<'a> {
        StepWriter {
            store,
            clock: &self.clock,
            randomness: &self.randomness,
            server: self.server.clone(),
        }
    }
}

/// The layout sequence.
pub(super) fn layout_sequence() -> SequenceName {
    SequenceName::new(LAYOUT_SEQUENCE).unwrap()
}

/// A text node.
fn text(value: &str) -> Node {
    Node::Text(value.to_owned())
}

/// A body of `contract` holding `fields` besides its envelope.
pub(super) fn body_of(contract: &str, fields: Vec<(&str, Node)>) -> StepBody {
    let mut properties = vec![
        ("contract".to_owned(), text(contract)),
        ("contract_version".to_owned(), text("1.0.0")),
    ];
    properties.extend(
        fields
            .into_iter()
            .map(|(name, node)| (name.to_owned(), node)),
    );
    StepBody {
        contract: contract.to_owned(),
        contract_version: "1.0.0".to_owned(),
        as_read: Node::Object(properties.into_iter().collect()),
    }
}

/// The integer node `value`.
pub(super) fn integer(value: i64) -> Node {
    Node::Integer(SafeInteger::new(value).unwrap())
}

/// A `ceyx.layout` body naming `layout`.
pub(super) fn layout_body(layout: i64) -> StepBody {
    body_of("ceyx.layout", vec![("layout", integer(layout))])
}

/// Writes `holding` as the step after `after` of the layout sequence of `store`.
pub(super) async fn write_layout_step(
    store: &dyn ObjectStore,
    after: Option<&Step>,
    holding: StepHolding,
) -> Step {
    let ports = Ports::new(50);
    let step = NewStep {
        holding,
        record_id: None,
        claim: None,
    };
    let outcome = ports
        .writer(store)
        .write(&layout_sequence(), after, step)
        .await
        .unwrap();
    let WriteOutcome::Written(step) = outcome else {
        panic!("taken");
    };
    step
}

/// A store whose layout sequence holds one state step of `body`.
pub(super) async fn store_with(body: StepBody) -> FakeStore {
    let store = FakeStore::default();
    write_layout_step(&store, None, StepHolding::State(body)).await;
    store.take_sent();
    store
}

/// The code of `failure`.
pub(super) fn code_of(failure: &Failure) -> &str {
    failure.code_text()
}

/// A store that yields to the other tasks before every request, so that two callers run
/// together interleave at each request.
pub(super) struct YieldingStore<'a>(pub(super) &'a FakeStore);

impl ObjectStore for YieldingStore<'_> {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            tokio::task::yield_now().await;
            self.0.create(name, body).await
        })
    }

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            tokio::task::yield_now().await;
            self.0.read(name, maximum_bytes).await
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            tokio::task::yield_now().await;
            self.0.list(prefix).await
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async move {
            tokio::task::yield_now().await;
            self.0.delete(name).await
        })
    }
}

/// A store that stores the object it holds, as another server would, just before the first
/// create it is asked for.
pub(super) struct PlantingStore<'a> {
    /// The store.
    pub(super) store: &'a FakeStore,
    /// The name and the bytes to store before the first create.
    pub(super) planted: Mutex<Option<(String, Vec<u8>)>>,
}

impl ObjectStore for PlantingStore<'_> {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        if let Some((planted, bytes)) = self.planted.lock().unwrap().take() {
            self.store.put(&planted, bytes);
        }
        self.store.create(name, body)
    }

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        self.store.read(name, maximum_bytes)
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        self.store.list(prefix)
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.store.delete(name)
    }
}
