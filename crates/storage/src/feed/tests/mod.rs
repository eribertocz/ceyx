//! The tests of the feeds (STO-5.1, STO-5.9, STO-5.14, STO-5.15, STO-7.8, CON-39, CON-40), with
//! the fake store of the sequences, one file per part: the records and their readers, starting,
//! writing, and a closed feed and leaving.

mod closed;
mod dropped;
mod life;
mod records;
mod start;
mod unwritten;
mod write;

use std::sync::Mutex;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::document::{ContractName, Node, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{Identity, Instant, StepBody, Uuid};

use super::body::feed_body;
use super::record::record_entry;
use super::{
    ContractRead, FeedRecord, FeedWriter, Layout, Notice, Outcome, Version, read_feed_step,
};
use crate::sequence::tests::fake_store::FakeStore;
use crate::sequence::{
    NewStep, SequenceName, Step, StepHolding, StepNumber, StepRead, StepWriter, WriteOutcome,
    read_step,
};
use crate::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture, unavailable};

/// 2026-12-10T09:00:12.500Z in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_212_500_000_000;

/// The clock and randomness ports of one test server.
pub(super) struct Ports {
    /// The clock.
    pub(super) clock: ManualClock,
    /// The randomness.
    pub(super) randomness: ScriptedRandomness,
}

impl Ports {
    /// The ports of server `seed`.
    pub(super) fn new(seed: u32) -> Self {
        let bytes = (0..60_000_u32)
            .map(|index| u8::try_from((index * 7 + seed * 13) % 251).unwrap())
            .collect();
        Self {
            clock: ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS)),
            randomness: ScriptedRandomness::new(bytes),
        }
    }

    /// The step writer of another server, of feed identity `server`, on `store`.
    pub(super) fn other<'a>(&'a self, store: &'a dyn ObjectStore, server: &str) -> StepWriter<'a> {
        StepWriter {
            store,
            clock: &self.clock,
            randomness: &self.randomness,
            server: Uuid::parse(server).unwrap(),
        }
    }
}

/// A feed identity of another server.
pub(super) const OTHER_SERVER: &str = "01938f2a-0000-7000-8000-000000000077";

/// The feed writer of a server of Ceyx 0.1.0 with `ports`, started on `store`.
pub(super) async fn start<'a>(store: &'a dyn ObjectStore, ports: &'a Ports) -> FeedWriter<'a> {
    FeedWriter::start(store, &ports.clock, &ports.randomness, version("0.1.0"))
        .await
        .unwrap()
}

/// The version `text`.
pub(super) fn version(text: &str) -> Version {
    Version::parse(text).unwrap()
}

/// The sequence `text`.
pub(super) fn sequence(text: &str) -> SequenceName {
    SequenceName::new(text).unwrap()
}

/// The step number `number`.
pub(super) fn number(number: u64) -> StepNumber {
    StepNumber::new(number).unwrap()
}

/// The feed of the feed identity `identity`.
pub(super) fn feed_of(identity: &Uuid) -> SequenceName {
    sequence(&format!("feeds/{}", identity.as_str()))
}

/// An announcement of step `step` of a dashboard.
pub(super) fn announcement(step: u64) -> FeedRecord {
    FeedRecord::Announcement {
        sequence: sequence("dashboards/0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0b20"),
        number: number(step),
    }
}

/// `count` announcements, of steps 1 to `count`.
pub(super) fn announcements(count: u64) -> Vec<FeedRecord> {
    (1..=count).map(announcement).collect()
}

/// A sign of life naming 64 contracts, about 3 KiB.
pub(super) fn large_alive() -> FeedRecord {
    let contracts = (0..64_usize)
        .map(|index| ContractRead {
            contract: ContractName::ALL[index % ContractName::ALL.len()],
            version: version(&format!("1.0.{index}")),
        })
        .collect();
    FeedRecord::Alive {
        version: version("0.1.0"),
        layouts: vec![Layout::new(1).unwrap()],
        contracts,
        configuration: identity('7'),
    }
}

/// The identity of 64 digits `digit`.
pub(super) fn identity(digit: char) -> Identity {
    Identity::parse(&format!("sha256:{}", String::from(digit).repeat(64))).unwrap()
}

/// The records of the example `a_publish_and_notices.json` of `ceyx.feed_records`.
pub(super) fn example_records() -> Vec<FeedRecord> {
    let dashboard = sequence("dashboards/0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0b20");
    let draft = sequence("drafts/0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0b10");
    vec![
        FeedRecord::Alive {
            version: version("0.1.0"),
            layouts: vec![Layout::new(1).unwrap()],
            contracts: vec![
                ContractRead {
                    contract: ContractName::Dashboard,
                    version: version("1.0.0"),
                },
                ContractRead {
                    contract: ContractName::Step,
                    version: version("1.0.0"),
                },
            ],
            configuration: identity('7'),
        },
        FeedRecord::Announcement {
            sequence: dashboard.clone(),
            number: number(12),
        },
        FeedRecord::Done {
            sequence: dashboard,
            number: number(12),
            outcome: Outcome::Done,
        },
        FeedRecord::Notice(Notice::DraftStep {
            sequence: draft.clone(),
            number: number(4),
        }),
        FeedRecord::Notice(Notice::WorkStep {
            sequence: sequence("work/0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0b30"),
            number: number(1),
        }),
        FeedRecord::Notice(Notice::Presence {
            draft: draft.clone(),
            session: identity('4'),
            at: Instant::parse("2026-06-30T09:15:02.250Z").unwrap(),
        }),
        FeedRecord::Done {
            sequence: draft,
            number: number(3),
            outcome: Outcome::Abandoned,
        },
    ]
}

/// The body of a feed step holding `records`.
pub(super) fn body_of(records: &[FeedRecord]) -> StepBody {
    let entries: Vec<_> = records
        .iter()
        .map(|record| record_entry(record).unwrap())
        .collect();
    feed_body(&entries).unwrap()
}

/// A `change` holding `body`.
pub(super) fn change(body: StepBody) -> NewStep {
    NewStep {
        holding: StepHolding::Change(body),
        record_id: None,
        claim: None,
    }
}

/// Writes `body` as step 1 of `name` from another server, and answers the step.
pub(super) async fn put_first(
    store: &dyn ObjectStore,
    name: &SequenceName,
    body: StepBody,
) -> Step {
    let ports = Ports::new(90);
    match ports
        .other(store, OTHER_SERVER)
        .write(name, None, change(body))
        .await
        .unwrap()
    {
        WriteOutcome::Written(step) => step,
        WriteOutcome::Taken(step) => panic!("taken: {step:?}"),
    }
}

/// Every step of `name`, from 1 to the first absent.
pub(super) async fn steps_of(store: &dyn ObjectStore, name: &SequenceName) -> Vec<Step> {
    let mut steps = Vec::new();
    let mut next = Some(StepNumber::FIRST);
    while let Some(current) = next {
        match read_step(store, name, current).await.unwrap() {
            StepRead::Found(step) => steps.push(step),
            StepRead::Absent => break,
        }
        next = current.next();
    }
    steps
}

/// The records of every step of `name`, one list per step.
pub(super) async fn records_of(
    store: &dyn ObjectStore,
    name: &SequenceName,
) -> Vec<Vec<FeedRecord>> {
    steps_of(store, name)
        .await
        .iter()
        .map(|step| read_feed_step(step).unwrap())
        .collect()
}

/// The canonical bytes of the body of `step`.
pub(super) fn body_bytes(step: &Step) -> Vec<u8> {
    canonical_bytes(&step.document().body.as_ref().unwrap().as_read)
}

/// The code of `failure`.
pub(super) fn code(failure: &Failure) -> &'static str {
    failure.code_text()
}

/// The fields each record may hold, by its kind and topic (CON-39.2).
fn allowed_fields(kind: &str, topic: Option<&str>) -> &'static [&'static str] {
    match (kind, topic) {
        ("announcement", _) => &["kind", "number", "sequence"],
        ("done", _) => &["kind", "number", "outcome", "sequence"],
        ("notice", Some("presence")) => &["at", "kind", "sequence", "session", "topic"],
        ("notice", _) => &["kind", "number", "sequence", "topic"],
        ("alive", _) => &["configuration", "contracts", "kind", "layouts", "version"],
        _ => &["kind"],
    }
}

/// Fails unless every record of every feed of `store` holds exactly the fields of CON-39.2, and
/// each text is a kind, a topic, an outcome, a contract or an identifier, a number or an
/// instant: never a name, a title or a text (STO-5.15).
pub(super) async fn assert_identifiers_only(store: &FakeStore) {
    let mut feeds: Vec<String> = store
        .names()
        .iter()
        .filter(|name| name.starts_with("feeds/"))
        .filter_map(|name| name.rsplitn(3, '/').nth(2).map(str::to_owned))
        .collect();
    feeds.dedup();
    for feed in feeds {
        for step in steps_of(store, &sequence(&feed)).await {
            let Node::Object(body) = &step.document().body.as_ref().unwrap().as_read else {
                panic!("a body that is not an object");
            };
            let (_, Node::List(records)) = body.iter().find(|(name, _)| name == "records").unwrap()
            else {
                panic!("records that are not a list");
            };
            records.iter().for_each(assert_record_identifiers_only);
        }
    }
}

/// Fails unless `record` holds exactly the fields of its kind, of identifiers and numbers.
fn assert_record_identifiers_only(record: &Node) {
    let Node::Object(fields) = record else {
        panic!("a record that is not an object");
    };
    let text = |name: &str| {
        fields.iter().find_map(|(field, node)| match node {
            Node::Text(text) if field == name => Some(text.as_str()),
            _ => None,
        })
    };
    let mut names: Vec<&str> = fields.iter().map(|(name, _)| name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, allowed_fields(text("kind").unwrap(), text("topic")));
    for (_, node) in fields {
        assert_identifier_or_number(node);
    }
}

/// Fails unless `node` is a number, or a text of a closed list or of the form of an identifier,
/// a sequence, a version or an instant, or a list or object of them.
fn assert_identifier_or_number(node: &Node) {
    const CLOSED: [&str; 12] = [
        "announcement",
        "done",
        "notice",
        "alive",
        "leaving",
        "closed",
        "draft_step",
        "work_step",
        "session_step",
        "presence",
        "abandoned",
        "done",
    ];
    match node {
        Node::Integer(_) => {}
        Node::Text(text) => assert!(
            CLOSED.contains(&text.as_str())
                || ContractName::from_name(text).is_some()
                || Identity::parse(text).is_some()
                || Instant::parse(text).is_some()
                || Version::parse(text).is_some()
                || is_identifier_sequence(text),
            "a text in a record: {text}"
        ),
        Node::List(items) => items.iter().for_each(assert_identifier_or_number),
        Node::Object(fields) => fields
            .iter()
            .for_each(|(_, node)| assert_identifier_or_number(node)),
        Node::Boolean(_) | Node::Value(_) => panic!("not an identifier or a number"),
    }
}

/// Whether `text` is a sequence named by identifiers: words of lowercase letters, digits and
/// `-`, separated by `/`.
fn is_identifier_sequence(text: &str) -> bool {
    text.split('/').all(|part| {
        !part.is_empty()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    })
}

/// Which creates under `feeds/` of a [`TestStore`] fail.
#[derive(Default, PartialEq, Eq)]
enum Failing {
    /// None.
    #[default]
    None,
    /// The one of this number, counted from 1.
    One(usize),
    /// Every one.
    Every,
}

/// What a [`TestStore`] does besides the fake store.
#[derive(Default)]
struct Script {
    /// Answers the reads and lists under `registry/` as if it had no step, until a create in
    /// it: a store that lists and reads late (STO-4.1).
    stale_registry: bool,
    /// Which creates under `feeds/` fail.
    failing: Failing,
    /// Whether the failing create writes the object before it fails.
    writes_before_failing: bool,
    /// The creates under `feeds/` so far.
    feed_creates: usize,
}

/// The fake store, with a registry read late once or a create of a feed that fails.
#[derive(Default)]
pub(super) struct TestStore {
    /// The fake store.
    pub(super) inner: FakeStore,
    /// What it does besides.
    script: Mutex<Script>,
}

impl TestStore {
    /// From now on, answers the reads and lists of the registry as if it had no step, until
    /// the next create in it.
    pub(super) fn read_registry_late(&self) {
        self.script.lock().unwrap().stale_registry = true;
    }

    /// A store whose create number `number` under `feeds/` fails, after writing its object
    /// when `writes` holds.
    pub(super) fn failing_feed_create(number: usize, writes: bool) -> Self {
        let store = Self::default();
        let mut script = store.script.lock().unwrap();
        script.failing = Failing::One(number);
        script.writes_before_failing = writes;
        drop(script);
        store
    }

    /// Fails every create under `feeds/` from now on, or none.
    pub(super) fn cut_feeds(&self, cut: bool) {
        self.script.lock().unwrap().failing = if cut { Failing::Every } else { Failing::None };
    }

    /// Whether this call on `name` answers as if the registry had no step.
    fn hides(&self, name: &str) -> bool {
        let script = self.script.lock().unwrap();
        script.stale_registry && name.starts_with("registry/")
    }
}

impl ObjectStore for TestStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        let fails = {
            let mut script = self.script.lock().unwrap();
            if name.as_str().starts_with("registry/") {
                script.stale_registry = false;
            }
            let is_of_a_feed = name.as_str().starts_with("feeds/");
            script.feed_creates += usize::from(is_of_a_feed);
            let is_failing = script.failing == Failing::Every
                || script.failing == Failing::One(script.feed_creates);
            (is_of_a_feed && is_failing).then_some(script.writes_before_failing)
        };
        match fails {
            None => self.inner.create(name, body),
            Some(writes) => Box::pin(async move {
                if writes {
                    self.inner.put(name.as_str(), body);
                }
                Err(unavailable())
            }),
        }
    }

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        if self.hides(name.as_str()) {
            return Box::pin(async { Ok(ReadOutcome::Absent) });
        }
        self.inner.read(name, maximum_bytes)
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        if self.hides(prefix) {
            return Box::pin(async { Ok(Vec::new()) });
        }
        self.inner.list(prefix)
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.inner.delete(name)
    }
}
