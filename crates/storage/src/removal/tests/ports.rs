//! What the tests of the library's sequences and of the work of one server share: the ports of
//! a test server, a store whose every request lets the other futures run, and the published
//! files of a contract.

use std::path::{Path, PathBuf};
use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::document::{
    DocumentLimits, MaxDepth, MaxDocumentBytes, Node, read_json_object,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{StepBody, Uuid};

use crate::act::ActWitness;
use crate::feed::Outcome;
use crate::sequence::tests::fake_store::FakeStore;
use crate::sequence::{
    NewStep, SequenceName, Step, StepHolding, StepNumber, StepPlace, StepRead, StepWriter,
    WriteOutcome, read_step,
};
use crate::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

/// 2026-12-10T09:00:12.500Z in nanoseconds since 1970.
pub(crate) const START_NANOSECONDS: i128 = 1_796_893_212_500_000_000;

/// The clock and randomness ports and the feed identity of one test server.
pub(crate) struct Ports {
    /// The clock.
    pub(crate) clock: ManualClock,
    /// The randomness.
    pub(crate) randomness: ScriptedRandomness,
    /// The feed identity.
    pub(crate) server: Uuid,
}

impl Ports {
    /// The ports of server `seed`.
    pub(crate) fn new(seed: u32) -> Self {
        let bytes = (0..200_000_u32)
            .map(|index| u8::try_from((index * 7 + seed * 13) % 251).unwrap())
            .collect();
        Self {
            clock: ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS)),
            randomness: ScriptedRandomness::new(bytes),
            server: Uuid::parse(&format!("01938f2a-0000-7000-8000-{seed:012}")).unwrap(),
        }
    }

    /// The writer of this server on `store`.
    pub(crate) fn writer<'a>(&'a self, store: &'a dyn ObjectStore) -> StepWriter<'a> {
        StepWriter {
            store,
            clock: &self.clock,
            randomness: &self.randomness,
            server: self.server.clone(),
        }
    }

    /// Moves the clock `seconds` forward.
    pub(crate) fn wait(&self, seconds: u64) {
        self.clock.advance(Duration::from_secs(seconds));
    }
}

/// A store that lets the other futures run before each request, so that two servers joined in
/// one test interleave their reads and creates as two servers at once would.
pub(crate) struct YieldingStore<'a>(pub(crate) &'a FakeStore);

impl ObjectStore for YieldingStore<'_> {
    fn create<'b>(&'b self, name: &'b ObjectName, body: Vec<u8>) -> StoreFuture<'b, CreateOutcome> {
        Box::pin(async move {
            tokio::task::yield_now().await;
            self.0.create(name, body).await
        })
    }

    fn read<'b>(
        &'b self,
        name: &'b ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'b, ReadOutcome> {
        Box::pin(async move {
            tokio::task::yield_now().await;
            self.0.read(name, maximum_bytes).await
        })
    }

    fn list<'b>(&'b self, prefix: &'b str) -> StoreFuture<'b, Vec<ObjectName>> {
        Box::pin(async move {
            tokio::task::yield_now().await;
            self.0.list(prefix).await
        })
    }

    fn delete<'b>(&'b self, name: &'b ObjectName) -> StoreFuture<'b, ()> {
        self.0.delete(name)
    }
}

/// The sequence `name`.
pub(crate) fn sequence(name: &str) -> SequenceName {
    SequenceName::new(name).unwrap()
}

/// Every step of `sequence` in `store`, in order.
pub(crate) async fn steps_of(store: &dyn ObjectStore, sequence: &SequenceName) -> Vec<Step> {
    let mut steps = Vec::new();
    let mut number = StepNumber::FIRST;
    while let StepRead::Found(step) = read_step(store, sequence, number).await.unwrap() {
        steps.push(step);
        number = number.next().unwrap();
    }
    steps
}

/// Writes `holding` as the step of `sequence` after `after`, by a server of the test.
pub(crate) async fn put(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
    after: Option<&Step>,
    holding: StepHolding,
) -> Step {
    let ports = Ports::new(50);
    let step = NewStep {
        holding,
        record_id: None,
        claim: None,
    };
    match ports
        .writer(store)
        .write(sequence, after, step)
        .await
        .unwrap()
    {
        WriteOutcome::Written(step) => step,
        WriteOutcome::Taken(_) => panic!("the step of the test was taken"),
    }
}

/// The step body of the tree `tree`, a `contract` of version 1.0.0.
pub(crate) fn raw_body(contract: &str, tree: Node) -> StepBody {
    StepBody {
        contract: contract.to_owned(),
        contract_version: "1.0.0".to_owned(),
        as_read: tree,
    }
}

/// The published files of `contract` under `contracts/<kind>`, but `expected.json`.
pub(crate) fn published(kind: &str, contract: &str) -> Vec<PathBuf> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../contracts")
        .join(kind)
        .join(contract);
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.file_name().is_some_and(|name| name != "expected.json"))
        .collect();
    files.sort();
    files
}

/// The tree of the JSON file `path`.
pub(crate) fn tree_of(path: &Path) -> Node {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(5_000_000).unwrap(),
        depth: MaxDepth::new(32).unwrap(),
    };
    read_json_object(&std::fs::read(path).unwrap(), limits).unwrap()
}

/// The code of `failure`.
pub(crate) fn code(failure: &Failure) -> &str {
    failure.code_text()
}

/// What a [`Witness`] was asked, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Witnessed {
    /// The activity record `attempted` and the announcement of the step.
    Announced(StepPlace),
    /// The feed record "done" of the step, with its outcome.
    Done(StepPlace, Outcome),
}

/// A witness of acts that records what it is asked, and moves `clock` forward by `delay`
/// seconds at each announcement.
pub(crate) struct Witness<'a> {
    /// What it was asked.
    pub(crate) asked: std::sync::Mutex<Vec<Witnessed>>,
    /// The clock of the server of the act.
    pub(crate) clock: &'a ManualClock,
    /// The seconds each announcement takes.
    pub(crate) delay: u64,
}

impl<'a> Witness<'a> {
    /// A witness on `clock` whose announcements take `delay` seconds.
    pub(crate) fn new(clock: &'a ManualClock, delay: u64) -> Self {
        Self {
            asked: std::sync::Mutex::new(Vec::new()),
            clock,
            delay,
        }
    }

    /// What it was asked, in order.
    pub(crate) fn asked(&self) -> Vec<Witnessed> {
        self.asked.lock().unwrap().clone()
    }
}

impl ActWitness for Witness<'_> {
    fn announce<'b>(&'b self, place: &'b StepPlace) -> StoreFuture<'b, String> {
        Box::pin(async move {
            let mut asked = self.asked.lock().unwrap();
            asked.push(Witnessed::Announced(place.clone()));
            self.clock.advance(Duration::from_secs(self.delay));
            Ok(format!("record-{}", asked.len()))
        })
    }

    fn done<'b>(&'b self, place: &'b StepPlace, outcome: Outcome) -> StoreFuture<'b, ()> {
        Box::pin(async move {
            self.asked
                .lock()
                .unwrap()
                .push(Witnessed::Done(place.clone(), outcome));
            Ok(())
        })
    }
}

/// A store that answers its first `allowed` requests from a [`FakeStore`] and fails every later
/// one with `CYX_STO_UNAVAILABLE`, as a store cut in the middle of an act.
pub(crate) struct FailingStore<'a> {
    /// The store.
    store: &'a FakeStore,
    /// The requests still answered.
    allowed: std::sync::atomic::AtomicUsize,
}

impl<'a> FailingStore<'a> {
    /// The store `store` cut after `allowed` requests.
    pub(crate) const fn new(store: &'a FakeStore, allowed: usize) -> Self {
        Self {
            store,
            allowed: std::sync::atomic::AtomicUsize::new(allowed),
        }
    }

    /// Whether the next request is answered; counts it.
    fn answers(&self) -> bool {
        self.allowed
            .fetch_update(
                std::sync::atomic::Ordering::SeqCst,
                std::sync::atomic::Ordering::SeqCst,
                |left| left.checked_sub(1),
            )
            .is_ok()
    }
}

impl ObjectStore for FailingStore<'_> {
    fn create<'b>(&'b self, name: &'b ObjectName, body: Vec<u8>) -> StoreFuture<'b, CreateOutcome> {
        if self.answers() {
            return self.store.create(name, body);
        }
        Box::pin(async { Err(crate::store::unavailable()) })
    }

    fn read<'b>(
        &'b self,
        name: &'b ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'b, ReadOutcome> {
        if self.answers() {
            return self.store.read(name, maximum_bytes);
        }
        Box::pin(async { Err(crate::store::unavailable()) })
    }

    fn list<'b>(&'b self, prefix: &'b str) -> StoreFuture<'b, Vec<ObjectName>> {
        if self.answers() {
            return self.store.list(prefix);
        }
        Box::pin(async { Err(crate::store::unavailable()) })
    }

    fn delete<'b>(&'b self, name: &'b ObjectName) -> StoreFuture<'b, ()> {
        self.store.delete(name)
    }
}

/// Runs `act` on a copy of the objects of `store` cut after 0, 1, 2… requests, until it
/// succeeds, and checks that each cut answers `CYX_STO_UNAVAILABLE`. It answers the number of
/// cuts that failed.
pub(crate) async fn every_cut<F, T>(store: &FakeStore, act: F) -> usize
where
    F: AsyncFn(&dyn ObjectStore) -> Result<T, Failure>,
{
    for allowed in 0..1_000 {
        let copy = FakeStore::default();
        for name in store.names() {
            let object = ObjectName::new(&name).unwrap();
            if let ReadOutcome::Found(bytes) = store.read(&object, u64::MAX).await.unwrap() {
                copy.put(&name, bytes);
            }
        }
        let cut = FailingStore::new(&copy, allowed);
        match act(&cut).await {
            Ok(_) => return allowed,
            Err(failure) => assert_eq!(failure, crate::store::unavailable(), "cut after {allowed}"),
        }
    }
    panic!("the act never succeeded");
}
