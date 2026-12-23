//! The tests of the follower (STO-5.3, STO-5.8, STO-5.9, STO-5.10, STO-7.5, STO-7.8), with a
//! store in memory of their own, one file per part: reading the feeds, the announcements, the
//! signs of life and closing, and being behind.

mod ahead;
mod announcements;
mod begin;
mod behind;
mod life;
mod reading;
mod standing;

use std::collections::BTreeMap;
use std::future::{Future, poll_fn};
use std::sync::Mutex;
use std::task::Poll;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::document::ContractName;
use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::generated::{Identity, Uuid};
use ceyx_storage::feed::{ContractRead, FeedRecord, FeedWriter, Layout, Outcome, Version};
use ceyx_storage::sequence::{
    NewStep, SequenceName, Step, StepHolding, StepNumber, StepPlace, StepRead, StepWriter,
    WriteOutcome, read_step,
};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use super::{FeedSink, Follower};

/// 2026-12-10T09:00:12.500Z in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_212_500_000_000;

/// The feed identity of the server whose follower is tested.
const OWN: &str = "01938f2a-0000-7000-8000-0000000000aa";

/// The feed identity of a second follower.
pub(super) const SECOND: &str = "01938f2a-0000-7000-8000-0000000000bb";

/// The sequence of the item the announcements name.
const ITEM: &str = "dashboards/0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0b20";

/// What the store in memory holds and counts.
#[derive(Default)]
struct State {
    /// The objects, by name.
    objects: BTreeMap<String, Vec<u8>>,
    /// Objects created at the next create of their name, before it is answered.
    created_first: BTreeMap<String, Vec<u8>>,
    /// Whether the next create is kept aside and answered "created".
    hold_next: bool,
    /// The create kept aside.
    held: Option<(String, Vec<u8>)>,
    /// Whether every operation fails.
    failing: bool,
    /// The names read, in order.
    reads: Vec<String>,
}

/// A store in memory.
#[derive(Default)]
pub(super) struct MemoryStore(Mutex<State>);

impl MemoryStore {
    /// Makes every operation fail, or answer again.
    pub(super) fn fail(&self, failing: bool) {
        self.0.lock().unwrap().failing = failing;
    }

    /// Stores `bytes` under `name`, as a step no writer of the test made.
    pub(super) fn put(&self, name: &str, bytes: Vec<u8>) {
        self.0
            .lock()
            .unwrap()
            .objects
            .insert(name.to_owned(), bytes);
    }

    /// Removes the object `name`.
    pub(super) fn remove(&self, name: &str) {
        self.0.lock().unwrap().objects.remove(name);
    }

    /// The bytes stored under `name`.
    pub(super) fn get(&self, name: &str) -> Vec<u8> {
        self.0.lock().unwrap().objects[name].clone()
    }

    /// Keeps the next create aside, answered "created", for [`Self::create_held_first`].
    pub(super) fn hold_next_create(&self) {
        self.0.lock().unwrap().hold_next = true;
    }

    /// Creates the create kept aside at the next create of its name, just before it.
    pub(super) fn create_held_first(&self) {
        let mut state = self.0.lock().unwrap();
        let (name, bytes) = state.held.take().unwrap();
        state.created_first.insert(name, bytes);
    }

    /// The names of every object.
    pub(super) fn names(&self) -> Vec<String> {
        self.0.lock().unwrap().objects.keys().cloned().collect()
    }

    /// The names read since the last call.
    pub(super) fn take_reads(&self) -> Vec<String> {
        std::mem::take(&mut self.0.lock().unwrap().reads)
    }
}

/// The failure of a store that cannot be reached.
fn unreachable_store() -> Failure {
    Failure::retry_after(
        RetryAfterErrorCode::STO_UNAVAILABLE,
        RetryAfterSeconds::new(5).unwrap(),
    )
}

impl ObjectStore for MemoryStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let mut state = self.0.lock().unwrap();
            if state.failing {
                return Err(unreachable_store());
            }
            if std::mem::take(&mut state.hold_next) {
                state.held = Some((name.as_str().to_owned(), body));
                return Ok(CreateOutcome::Created);
            }
            if let Some(first) = state.created_first.remove(name.as_str()) {
                state.objects.insert(name.as_str().to_owned(), first);
            }
            if state.objects.contains_key(name.as_str()) {
                return Ok(CreateOutcome::Exists);
            }
            state.objects.insert(name.as_str().to_owned(), body);
            Ok(CreateOutcome::Created)
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, _: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            let mut state = self.0.lock().unwrap();
            if state.failing {
                return Err(unreachable_store());
            }
            state.reads.push(name.as_str().to_owned());
            Ok(state
                .objects
                .get(name.as_str())
                .map_or(ReadOutcome::Absent, |bytes| {
                    ReadOutcome::Found(bytes.clone())
                }))
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            let state = self.0.lock().unwrap();
            if state.failing {
                return Err(unreachable_store());
            }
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

/// What a sink was handed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Handed {
    /// The records of step `number` of the feed of `feed`.
    Records(Uuid, u64, Vec<FeedRecord>),
    /// Step `number` of `sequence` settled.
    Settled(String, u64),
}

/// A sink that keeps what it is handed.
#[derive(Default)]
pub(super) struct RecordingSink(Mutex<Vec<Handed>>);

impl RecordingSink {
    /// What the sink was handed since the last call.
    pub(super) fn take(&self) -> Vec<Handed> {
        std::mem::take(&mut self.0.lock().unwrap())
    }
}

impl FeedSink for RecordingSink {
    fn record(&self, feed: &Uuid, place: &StepPlace, records: &[FeedRecord]) {
        self.0.lock().unwrap().push(Handed::Records(
            feed.clone(),
            place.number.get(),
            records.to_vec(),
        ));
    }

    fn settled(&self, place: &StepPlace) {
        self.0.lock().unwrap().push(Handed::Settled(
            place.sequence.as_str().to_owned(),
            place.number.get(),
        ));
    }
}

/// The clock of a test and the randomness of its servers.
pub(super) struct Ports {
    /// The clock every server of the test reads.
    pub(super) clock: ManualClock,
    /// The randomness of the follower.
    pub(super) follower: ScriptedRandomness,
    /// The randomness of the servers whose feeds are followed.
    pub(super) servers: [ScriptedRandomness; 2],
}

/// Randomness of `seed`.
fn randomness(seed: u32) -> ScriptedRandomness {
    ScriptedRandomness::new(
        (0..60_000_u32)
            .map(|index| u8::try_from((index * 7 + seed * 13) % 251).unwrap())
            .collect(),
    )
}

impl Ports {
    /// The ports of a test.
    pub(super) fn new() -> Self {
        Self {
            clock: ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS)),
            follower: randomness(1),
            servers: [randomness(2), randomness(3)],
        }
    }

    /// Moves the clock forward by `seconds`.
    pub(super) fn advance(&self, seconds: u64) {
        self.clock.advance(Duration::from_secs(seconds));
    }

    /// The follower of the server [`OWN`] on `store`.
    pub(super) fn follower<'a>(&'a self, store: &'a MemoryStore) -> Follower<'a> {
        Follower::new(store, &self.clock, &self.follower, uuid(OWN))
    }

    /// The feed writer of server `index`, started on `store`.
    pub(super) async fn server<'a>(
        &'a self,
        store: &'a MemoryStore,
        index: usize,
    ) -> FeedWriter<'a> {
        FeedWriter::start(store, &self.clock, &self.servers[index], version("0.1.0"))
            .await
            .unwrap()
    }

    /// Writes a step after `after` in the item's sequence, as server `index` would: a change.
    pub(super) async fn item_step(
        &self,
        store: &MemoryStore,
        index: usize,
        after: Option<&Step>,
    ) -> Step {
        let writer = StepWriter {
            store,
            clock: &self.clock,
            randomness: &self.servers[index],
            server: uuid("01938f2a-0000-7000-8000-000000000077"),
        };
        let step = NewStep {
            holding: StepHolding::Change(super::close::closed_body()),
            record_id: None,
            claim: None,
        };
        match writer.write(&sequence(ITEM), after, step).await.unwrap() {
            WriteOutcome::Written(step) => step,
            WriteOutcome::Taken(_) => panic!("the item step was taken"),
        }
    }
}

/// The uuid `text`.
pub(super) fn uuid(text: &str) -> Uuid {
    Uuid::parse(text).unwrap()
}

/// The version `text`.
pub(super) fn version(text: &str) -> Version {
    Version::parse(text).unwrap()
}

/// The sequence `text`.
pub(super) fn sequence(text: &str) -> SequenceName {
    SequenceName::new(text).unwrap()
}

/// The feed of `identity`.
pub(super) fn feed_of(identity: &Uuid) -> SequenceName {
    sequence(&format!("feeds/{}", identity.as_str()))
}

/// The object name of step `number` of `sequence`.
pub(super) fn step_name(sequence: &SequenceName, number: u64) -> String {
    sequence
        .step_object(StepNumber::new(number).unwrap())
        .unwrap()
        .as_str()
        .to_owned()
}

/// Step `number` of `sequence`, when present.
pub(super) async fn step_at(
    store: &MemoryStore,
    sequence: &SequenceName,
    number: u64,
) -> Option<Step> {
    match read_step(store, sequence, StepNumber::new(number).unwrap())
        .await
        .unwrap()
    {
        StepRead::Found(step) => Some(step),
        StepRead::Absent => None,
    }
}

/// An announcement of step `number` of the item.
pub(super) fn announcement(number: u64) -> FeedRecord {
    FeedRecord::Announcement {
        sequence: sequence(ITEM),
        number: StepNumber::new(number).unwrap(),
    }
}

/// "done" `abandoned` for step `number` of the item.
pub(super) fn abandoned(number: u64) -> FeedRecord {
    FeedRecord::Done {
        sequence: sequence(ITEM),
        number: StepNumber::new(number).unwrap(),
        outcome: Outcome::Abandoned,
    }
}

/// A sign of life of Ceyx `text`.
pub(super) fn alive(text: &str) -> FeedRecord {
    configured(text, '7')
}

/// A sign of life of Ceyx `text` whose hash of roles and keys is 64 digits `digit`.
pub(super) fn configured(text: &str, digit: char) -> FeedRecord {
    FeedRecord::Alive {
        version: version(text),
        layouts: vec![Layout::new(1).unwrap()],
        contracts: vec![ContractRead {
            contract: ContractName::Step,
            version: version("1.0.0"),
        }],
        configuration: configuration(digit),
    }
}

/// The hash of roles and keys of 64 digits `digit`.
pub(super) fn configuration(digit: char) -> Identity {
    Identity::parse(&format!("sha256:{}", String::from(digit).repeat(64))).unwrap()
}

/// The feed identities and versions of the servers `follower` counts alive, in its order.
pub(super) fn living(follower: &Follower<'_>) -> Vec<(Uuid, Version)> {
    follower
        .alive()
        .into_iter()
        .map(|server| (server.identity, server.version))
        .collect()
}

/// Writes `records` in one step of `writer`'s feed.
pub(super) async fn write(writer: &mut FeedWriter<'_>, records: Vec<FeedRecord>) {
    let report = writer.write(records).await;
    assert_eq!(report.failure, None);
}

/// The code and the wait of `failure`.
pub(super) fn code(failure: &Failure) -> (&'static str, Option<u32>) {
    (
        failure.code_text(),
        failure.retry_after_seconds().map(RetryAfterSeconds::get),
    )
}

/// Settled step `number` of the item.
pub(super) fn settled(number: u64) -> Handed {
    Handed::Settled(ITEM.to_owned(), number)
}

/// The item's sequence.
pub(super) fn item() -> SequenceName {
    sequence(ITEM)
}

/// What a [`DelayedStore`] counts.
#[derive(Default)]
struct Counts {
    /// The reads started and not answered.
    in_flight: usize,
    /// The most reads in flight at once.
    most: usize,
    /// The reads started.
    started: u64,
    /// The reads started of the objects whose name starts with the prefix that fails.
    prefix_reads: usize,
}

/// A store in memory whose reads each take time on the manual clock, counting the reads in
/// flight; it can fail one read of the objects whose name starts with a prefix.
pub(super) struct DelayedStore<'a> {
    /// The store answering.
    inner: &'a MemoryStore,
    /// The clock the delays are measured on.
    clock: &'a ManualClock,
    /// Read `n` takes 10 ms times `1 + n % spread`.
    spread: u64,
    /// The prefix and the read of its objects, counted from 1, that fails.
    fail_at: Option<(String, usize)>,
    /// What it counts.
    counts: Mutex<Counts>,
}

impl<'a> DelayedStore<'a> {
    /// The store over `inner` whose reads are delayed on `clock`.
    pub(super) fn new(
        inner: &'a MemoryStore,
        ports: &'a Ports,
        spread: u64,
        fail_at: Option<(String, usize)>,
    ) -> Self {
        Self {
            inner,
            clock: &ports.clock,
            spread,
            fail_at,
            counts: Mutex::default(),
        }
    }

    /// The most reads that were in flight at once.
    pub(super) fn most_in_flight(&self) -> usize {
        self.counts.lock().unwrap().most
    }

    /// Notes a read of `name` started: its delay, or the failure it answers.
    fn start(&self, name: &ObjectName) -> Result<Duration, Failure> {
        let mut counts = self.counts.lock().unwrap();
        counts.started += 1;
        if let Some((prefix, at)) = &self.fail_at
            && name.as_str().starts_with(prefix.as_str())
        {
            counts.prefix_reads += 1;
            if counts.prefix_reads == *at {
                return Err(unreachable_store());
            }
        }
        counts.in_flight += 1;
        counts.most = counts.most.max(counts.in_flight);
        Ok(Duration::from_millis(
            10 * (1 + counts.started % self.spread),
        ))
    }
}

impl ObjectStore for DelayedStore<'_> {
    fn create<'b>(&'b self, name: &'b ObjectName, body: Vec<u8>) -> StoreFuture<'b, CreateOutcome> {
        self.inner.create(name, body)
    }

    fn read<'b>(&'b self, name: &'b ObjectName, maximum: u64) -> StoreFuture<'b, ReadOutcome> {
        Box::pin(async move {
            let delay = self.start(name)?;
            let started = self.clock.monotonic();
            poll_fn(|context| {
                if self.clock.monotonic().duration_since(started) >= Some(delay) {
                    Poll::Ready(())
                } else {
                    context.waker().wake_by_ref();
                    Poll::Pending
                }
            })
            .await;
            self.counts.lock().unwrap().in_flight -= 1;
            self.inner.read(name, maximum).await
        })
    }

    fn list<'b>(&'b self, prefix: &'b str) -> StoreFuture<'b, Vec<ObjectName>> {
        self.inner.list(prefix)
    }

    fn delete<'b>(&'b self, name: &'b ObjectName) -> StoreFuture<'b, ()> {
        self.inner.delete(name)
    }
}

/// The follower on `store`.
pub(super) fn follower_on<'a>(store: &'a DelayedStore<'a>, ports: &'a Ports) -> Follower<'a> {
    Follower::new(store, &ports.clock, &ports.follower, uuid(OWN))
}

/// One round of `follower` while the clock moves forward by 1 ms at every yield.
pub(super) async fn timed_round(
    follower: &mut Follower<'_>,
    sink: &dyn FeedSink,
    clock: &ManualClock,
) -> Result<(), Failure> {
    let mut round = Box::pin(follower.round(sink));
    poll_fn(|context| {
        let outcome = round.as_mut().poll(context);
        if outcome.is_pending() {
            clock.advance(Duration::from_millis(1));
            context.waker().wake_by_ref();
        }
        outcome
    })
    .await
}
