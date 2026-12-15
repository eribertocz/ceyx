//! The tests of the sessions of the index (SGN-4.2, SGN-4.10, STO-5.8, STO-7.6), with a store
//! in memory of their own, one file per part: the index across servers, and the sealed view the
//! follower reads.

mod index;
mod sealed_view;

use std::collections::BTreeMap;
use std::sync::Mutex;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::document::Node;
use ceyx_contracts::generated::{SessionsSessionKind, StepBody, Uuid};
use ceyx_storage::feed::{FeedRecord, FeedWriter, Outcome, Version};
use ceyx_storage::sequence::{NewStep, SequenceName, Step, StepHolding, StepNumber, WriteOutcome};
use ceyx_storage::session::{SealedSteps, SessionIdentifier, SessionKeys};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use super::{SESSION_BODY_VERSION, SESSION_CONTRACT, SealedView, SessionEntry, SessionPerson};
use crate::follow::Follower;

/// 2026-12-10T09:00:12.500Z in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_212_500_000_000;

/// The key of `keys.sessions` of the tests: the bytes 0x20 to 0x3f.
const KEY: &str = "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";

/// Another key: the bytes 0x40 to 0x5f.
const OTHER_KEY: &str = "404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f";

/// The invented issuer.
const ISSUER: &str = "https://login.example.invalid/tenant";

/// The feed identity of the server whose follower is tested.
const FOLLOWER: &str = "01938f2a-0000-7000-8000-0000000000aa";

/// A store in memory, which counts its requests.
#[derive(Default)]
pub(super) struct MemoryStore {
    /// The objects, by name.
    objects: Mutex<BTreeMap<String, Vec<u8>>>,
}

impl MemoryStore {
    /// The object `name`.
    pub(super) fn object(&self, name: &str) -> Option<Vec<u8>> {
        self.objects.lock().unwrap().get(name).cloned()
    }

    /// Puts `bytes` as the object `name`.
    pub(super) fn put(&self, name: &str, bytes: Vec<u8>) {
        self.objects.lock().unwrap().insert(name.to_owned(), bytes);
    }
}

impl ObjectStore for MemoryStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let mut objects = self.objects.lock().unwrap();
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
                .object(name.as_str())
                .map_or(ReadOutcome::Absent, ReadOutcome::Found))
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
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

/// Randomness of `seed`.
fn randomness(seed: u32) -> ScriptedRandomness {
    ScriptedRandomness::new(
        (0..60_000_u32)
            .map(|index| u8::try_from((index * 7 + seed * 13) % 251).unwrap())
            .collect(),
    )
}

/// The keys of `keys.sessions` holding `key`.
pub(super) fn keys(key: &str) -> SessionKeys {
    SessionKeys::from_configured(&[key.as_bytes()]).unwrap()
}

/// The store, keys and ports of a test: two servers, one that writes and one that follows.
pub(super) struct Setup {
    /// The store.
    pub(super) store: MemoryStore,
    /// The keys of `keys.sessions`.
    pub(super) keys: SessionKeys,
    /// The clock of both servers.
    pub(super) clock: ManualClock,
    /// The randomness of the server that writes.
    pub(super) writer: ScriptedRandomness,
    /// The randomness of the server that follows.
    pub(super) follower: ScriptedRandomness,
}

impl Setup {
    /// A test with an empty store.
    pub(super) fn new() -> Self {
        Self {
            store: MemoryStore::default(),
            keys: keys(KEY),
            clock: ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS)),
            writer: randomness(2),
            follower: randomness(1),
        }
    }

    /// The feed of the server that writes, started.
    pub(super) async fn feed(&self) -> FeedWriter<'_> {
        FeedWriter::start(
            &self.store,
            &self.clock,
            &self.writer,
            Version::parse("0.2.0").unwrap(),
        )
        .await
        .unwrap()
    }

    /// The sealed steps of the server that writes.
    pub(super) fn writer_steps(&self) -> SealedSteps<'_> {
        SealedSteps {
            store: &self.store,
            keys: &self.keys,
            clock: &self.clock,
            randomness: &self.writer,
            server: Uuid::parse("01938f2a-0000-7000-8000-000000000001").unwrap(),
        }
    }

    /// The sealed steps of the server that follows.
    pub(super) fn follower_steps(&self) -> SealedSteps<'_> {
        SealedSteps {
            store: &self.store,
            keys: &self.keys,
            clock: &self.clock,
            randomness: &self.follower,
            server: uuid(FOLLOWER),
        }
    }

    /// The view of the store the follower follows.
    pub(super) fn view(&self) -> SealedView<'_> {
        SealedView::new(&self.store, &self.keys, &self.follower)
    }

    /// Creates the session of `seed` as STO-5.1 says, with `feed`: the announcement of its
    /// first step, the step, then `done` when `done` holds.
    pub(super) async fn create(&self, feed: &mut FeedWriter<'_>, seed: u8, done: bool) -> Step {
        let sequence = session(seed);
        let first = StepNumber::FIRST;
        write(feed, announcement(&sequence)).await;
        let Ok(WriteOutcome::Written(step)) = self
            .writer_steps()
            .write(&sequence, None, session_step(&entry(seed)))
            .await
            .unwrap()
        else {
            panic!("the step is written");
        };
        if done {
            let record = FeedRecord::Done {
                sequence,
                number: first,
                outcome: Outcome::Done,
            };
            write(feed, record).await;
        }
        step
    }
}

/// The follower of the test on `view`.
pub(super) fn follower<'a>(setup: &'a Setup, view: &'a SealedView<'a>) -> Follower<'a> {
    Follower::new(view, &setup.clock, &setup.follower, uuid(FOLLOWER))
}

/// The uuid `text`.
fn uuid(text: &str) -> Uuid {
    Uuid::parse(text).unwrap()
}

/// The sequence of the session whose 32 bytes are all `seed`.
pub(super) fn session(seed: u8) -> SequenceName {
    SessionIdentifier::from_bytes([seed; 32])
        .sequence()
        .unwrap()
}

/// The entry of the session of `seed`: an invented person, `sid` and start.
pub(super) fn entry(seed: u8) -> SessionEntry {
    SessionEntry {
        person: SessionPerson::new(ISSUER.to_owned(), format!("person-{}", seed % 2)),
        sid: Some(format!("provider-session-{seed}")),
        kind: SessionsSessionKind::Person,
        started: WallTime::from_unix_nanoseconds(START_NANOSECONDS),
    }
}

/// The state step of a session body holding `entry`.
pub(super) fn session_step(entry: &SessionEntry) -> NewStep {
    let mut fields = entry.fields().unwrap();
    fields.push((
        "contract".to_owned(),
        Node::Text(SESSION_CONTRACT.to_owned()),
    ));
    fields.push((
        "contract_version".to_owned(),
        Node::Text(SESSION_BODY_VERSION.to_owned()),
    ));
    fields.sort_by(|left, right| left.0.cmp(&right.0));
    NewStep {
        holding: StepHolding::State(StepBody {
            contract: SESSION_CONTRACT.to_owned(),
            contract_version: SESSION_BODY_VERSION.to_owned(),
            as_read: Node::Object(fields),
        }),
        record_id: None,
        claim: None,
    }
}

/// The announcement of the first step of `sequence`.
fn announcement(sequence: &SequenceName) -> FeedRecord {
    FeedRecord::Announcement {
        sequence: sequence.clone(),
        number: StepNumber::FIRST,
    }
}

/// Writes `record` in `feed`.
pub(super) async fn write(feed: &mut FeedWriter<'_>, record: FeedRecord) {
    let report = feed.write(vec![record]).await;
    assert_eq!(report.failure, None);
}

/// The object name of step `number` of `sequence`.
pub(super) fn step_name(sequence: &SequenceName, number: u64) -> String {
    sequence
        .step_object(StepNumber::new(number).unwrap())
        .unwrap()
        .as_str()
        .to_owned()
}

/// The other key of the tests.
pub(super) fn other_keys() -> SessionKeys {
    keys(OTHER_KEY)
}
