//! The tests of the check of a store and its repair (STO-11.1, STO-11.13, STO-11.14), with a
//! store in memory, one file per part.

mod changing;
mod check;
mod memory_store;
mod repair;
mod sealed;

use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::document::{ContractName, Node};
use ceyx_contracts::generated::{Identity, StepBody, Uuid};

use self::memory_store::{ListOrder, MemoryStore};
use super::{StoreReport, check_store, repair_store};
use crate::feed::{ContractRead, FeedRecord, FeedWriter, Layout, Version};
use crate::sequence::{
    ContentName, NewStep, SequenceName, Step, StepHolding, StepNumber, StepWriter, WriteOutcome,
    write_content,
};
use crate::store::ObjectStore;

/// 2026-12-10T09:00:12.500Z in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_212_500_000_000;

/// The clock and randomness ports and the feed identity of one test server.
pub(super) struct Ports {
    /// The clock.
    pub(super) clock: ManualClock,
    /// The randomness.
    randomness: ScriptedRandomness,
    /// The feed identity.
    server: Uuid,
}

impl Ports {
    /// The ports of server `seed`.
    pub(super) fn new(seed: u32) -> Self {
        let bytes = (0..120_000_u32)
            .map(|index| u8::try_from((index * 7 + seed * 13) % 251).unwrap())
            .collect();
        Self {
            clock: ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS)),
            randomness: ScriptedRandomness::new(bytes),
            server: Uuid::parse(&format!("01938f2a-0000-7000-8000-{seed:012}")).unwrap(),
        }
    }

    /// The writer of this server on `store`.
    fn writer<'a>(&'a self, store: &'a dyn ObjectStore) -> StepWriter<'a> {
        StepWriter {
            store,
            clock: &self.clock,
            randomness: &self.randomness,
            server: self.server.clone(),
        }
    }

    /// Moves the clock on by `seconds`.
    pub(super) fn wait(&self, seconds: u64) {
        self.clock.advance(Duration::from_secs(seconds));
    }
}

/// A text node.
fn text(value: &str) -> Node {
    Node::Text(value.to_owned())
}

/// An object node of `fields`.
fn object(fields: Vec<(&str, Node)>) -> Node {
    Node::Object(
        fields
            .into_iter()
            .map(|(name, node)| (name.to_owned(), node))
            .collect(),
    )
}

/// The identity `sha256:` and the hexadecimal digits of `digest`.
fn identity_of(digest: [u8; 32]) -> String {
    digest.iter().fold(String::from("sha256:"), |text, byte| {
        text + &format!("{byte:02x}")
    })
}

/// The body of a step of a draft: an edit as stored (CON-5.22), naming `snapshot` when given.
fn edit_body(snapshot: Option<&ContentName>) -> StepBody {
    let mut stored = vec![
        (
            "person",
            object(vec![
                ("issuer", text("https://id.example.org")),
                ("subject", text("5f1c9a2e")),
            ]),
        ),
        ("door", text("program")),
        ("client", text("Planning assistant")),
    ];
    if let Some(name) = snapshot {
        stored.push((
            "snapshot",
            object(vec![
                ("identity", text(&identity_of(name.digest()))),
                (
                    "generation",
                    Node::Integer(
                        ceyx_contracts::document::SafeInteger::new(i64::from(name.generation()))
                            .unwrap(),
                    ),
                ),
            ]),
        ));
    }
    let tree = object(vec![
        ("contract", text("ceyx.edit")),
        ("contract_version", text("1.0.0")),
        ("dashboard", text("d_7k2m")),
        ("base", text(&identity_of([7; 32]))),
        (
            "operations",
            Node::List(vec![object(vec![
                ("do", text("set_dashboard")),
                ("description", text("Quarterly sales")),
            ])]),
        ),
        ("stored", object(stored)),
    ]);
    StepBody {
        contract: "ceyx.edit".to_owned(),
        contract_version: "1.0.0".to_owned(),
        as_read: tree,
    }
}

/// Writes a draft `sequence` of `count` steps; the steps of `snapshots` name the content given
/// with them.
pub(super) async fn write_draft(
    store: &dyn ObjectStore,
    ports: &Ports,
    sequence: &str,
    count: u64,
    snapshots: &[(u64, ContentName)],
) {
    let sequence = SequenceName::new(sequence).unwrap();
    let writer = ports.writer(store);
    let mut last: Option<Step> = None;
    for number in 1..=count {
        let snapshot = snapshots
            .iter()
            .find_map(|(at, name)| (*at == number).then_some(name));
        let step = NewStep {
            holding: StepHolding::Change(edit_body(snapshot)),
            record_id: None,
            claim: None,
        };
        let WriteOutcome::Written(step) =
            writer.write(&sequence, last.as_ref(), step).await.unwrap()
        else {
            panic!("taken");
        };
        last = Some(step);
    }
}

/// Writes content holding `label` and answers its name.
pub(super) async fn content(store: &dyn ObjectStore, label: &str) -> ContentName {
    write_content(store, label.as_bytes().to_vec(), 0)
        .await
        .unwrap()
}

/// The object name of `name`.
pub(super) fn content_object(name: &ContentName) -> String {
    name.object_name().unwrap().as_str().to_owned()
}

/// The object name of step `number` of `sequence`.
pub(super) fn step_object(sequence: &str, number: u64) -> String {
    SequenceName::new(sequence)
        .unwrap()
        .step_object(StepNumber::new(number).unwrap())
        .unwrap()
        .as_str()
        .to_owned()
}

/// Changes the byte at `index` of the object `name`.
pub(super) fn alter(store: &MemoryStore, name: &str, index: usize) {
    let mut bytes = store.bytes(name);
    bytes[index] ^= 0x01;
    store.put(name, bytes);
}

/// Starts the feed of server `ports` and writes one sign of life in it, at the time of its
/// clock.
pub(super) async fn sign_of_life(store: &dyn ObjectStore, ports: &Ports) {
    let version = Version::parse("0.1.0").unwrap();
    let mut writer = FeedWriter::start(store, &ports.clock, &ports.randomness, version.clone())
        .await
        .unwrap();
    let alive = FeedRecord::Alive {
        version: version.clone(),
        layouts: vec![Layout::new(1).unwrap()],
        contracts: vec![ContractRead {
            contract: ContractName::Step,
            version,
        }],
        configuration: Identity::parse(&identity_of([3; 32])).unwrap(),
    };
    let report = writer.write(vec![alive]).await;
    assert_eq!(report.failure, None);
}

/// The report's names as texts: the damaged contents, then the dropped steps.
pub(super) fn listed(report: &StoreReport) -> (Vec<String>, Vec<String>) {
    let texts = |names: &[crate::store::ObjectName]| {
        names
            .iter()
            .map(|name| name.as_str().to_owned())
            .collect::<Vec<_>>()
    };
    (
        texts(report.damaged_contents()),
        texts(report.dropped_steps()),
    )
}

/// A new store in memory, sorted.
pub(super) fn new_store() -> MemoryStore {
    MemoryStore::new(ListOrder::Sorted)
}

/// The check of `store`, which must succeed.
pub(super) async fn checked(store: &dyn ObjectStore) -> StoreReport {
    check_store(store).await.unwrap()
}

/// The repair of `store` by `report` with `ports`.
pub(super) async fn repaired(
    store: &dyn ObjectStore,
    report: &StoreReport,
    ports: &Ports,
) -> Result<
    (),
    (
        ceyx_contracts::error::Failure,
        Option<crate::store::ObjectName>,
    ),
> {
    repair_store(store, report, &ports.clock).await
}
