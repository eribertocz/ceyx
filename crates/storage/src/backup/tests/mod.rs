//! The tests of backup and restore (STO-11.4, STO-11.9, STO-11.10, STO-11.16 to STO-11.18),
//! with a store in memory and archives in a temporary folder, one file per part.

mod backup;
mod bounded;
mod memory_store;
mod restore;
mod same_bytes;
mod sealed;

use std::io::Cursor;
use std::path::{Path, PathBuf};

use ceyx_archive::{Entry, read_archive, write_archive};
use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::document::{ContractName, Node, SafeInteger};
use ceyx_contracts::generated::{Identity, StepBody, Uuid};

use self::memory_store::MemoryStore;
use super::ArchiveFailure;
use crate::feed::{ContractRead, FeedRecord, FeedWriter, Layout, Version};
use crate::layout::ensure_layout;
use crate::sequence::{
    ContentName, NewStep, SequenceName, Step, StepHolding, StepNumber, StepWriter, WriteOutcome,
    write_content,
};
use crate::store::ObjectStore;

/// 2026-12-10T09:00:12.500Z in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_212_500_000_000;

/// The draft with snapshots of the tests.
pub(super) const DRAFT: &str = "drafts/d_7k2m";

/// The draft without snapshots of the tests.
pub(super) const PLAIN_DRAFT: &str = "drafts/d_9p4q";

/// The activity chain of the tests.
pub(super) const CHAIN: &str = "activity/2026-12-10/01938f2a-0000-7000-8000-000000000001";

/// The proof object of the tests.
pub(super) const PROOF: &str = "proof/0193-check";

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
    pub(super) fn writer<'a>(&'a self, store: &'a dyn ObjectStore) -> StepWriter<'a> {
        StepWriter {
            store,
            clock: &self.clock,
            randomness: &self.randomness,
            server: self.server.clone(),
        }
    }
}

/// A folder under the temporary directory for the test `name`, removed when dropped.
pub(super) struct TestFolder(PathBuf);

impl TestFolder {
    /// A new, empty folder for the test `name`.
    pub(super) fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("ceyx-storage-backup-{}-{name}", std::process::id()));
        if path.exists() {
            std::fs::remove_dir_all(&path).unwrap();
        }
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    /// The path of the file `name` in the folder.
    pub(super) fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// The names of the files of the folder, sorted.
    pub(super) fn files(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&self.0)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }
}

impl Drop for TestFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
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
        let generation = SafeInteger::new(i64::from(name.generation())).unwrap();
        stored.push((
            "snapshot",
            object(vec![
                ("identity", text(&identity_of(name.digest()))),
                ("generation", Node::Integer(generation)),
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

/// The body of a step of an activity chain: an activity group of the tests.
fn group_body(label: &str) -> StepBody {
    StepBody {
        contract: "ceyx.activity_group".to_owned(),
        contract_version: "1.0.0".to_owned(),
        as_read: object(vec![
            ("contract", text("ceyx.activity_group")),
            ("contract_version", text("1.0.0")),
            ("label", text(label)),
        ]),
    }
}

/// The body of a layout step naming `layout` (CON-42.1).
pub(super) fn layout_body(layout: i64) -> StepBody {
    StepBody {
        contract: "ceyx.layout".to_owned(),
        contract_version: "1.0.0".to_owned(),
        as_read: object(vec![
            ("contract", text("ceyx.layout")),
            ("contract_version", text("1.0.0")),
            ("layout", Node::Integer(SafeInteger::new(layout).unwrap())),
        ]),
    }
}

/// Writes `holdings` as the next steps of `sequence` after `after`, and answers the last.
pub(super) async fn write_steps(
    store: &dyn ObjectStore,
    ports: &Ports,
    sequence: &str,
    after: Option<Step>,
    holdings: Vec<StepHolding>,
) -> Option<Step> {
    let sequence = SequenceName::new(sequence).unwrap();
    let writer = ports.writer(store);
    let mut last = after;
    for holding in holdings {
        let step = NewStep {
            holding,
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
    last
}

/// The steps of a draft of `count` edits; the edits of `snapshots` name the content given with
/// them.
pub(super) fn edits(count: u64, snapshots: &[(u64, ContentName)]) -> Vec<StepHolding> {
    (1..=count)
        .map(|number| {
            let snapshot = snapshots
                .iter()
                .find_map(|(at, name)| (*at == number).then_some(name));
            StepHolding::Change(edit_body(snapshot))
        })
        .collect()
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

/// The store of test case 35: two drafts, one with snapshots, a layout step, an activity
/// chain, a feed with the registry, a proof object and a content no step names. Answers the
/// store and the names an archive of it holds, sorted.
pub(super) async fn full_store() -> (MemoryStore, Vec<String>) {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    ensure_layout(&ports.writer(&store)).await.unwrap();
    let first = content(&store, "first version").await;
    let third = content(&store, "third version").await;
    let unnamed = content(&store, "a version no step names").await;
    let snapshots = [(1, first), (3, third)];
    write_steps(&store, &ports, DRAFT, None, edits(3, &snapshots)).await;
    write_steps(&store, &ports, PLAIN_DRAFT, None, edits(2, &[])).await;
    let groups = vec![
        StepHolding::Change(group_body("first group")),
        StepHolding::Change(group_body("second group")),
    ];
    write_steps(&store, &ports, CHAIN, None, groups).await;
    sign_of_life(&store, &ports).await;
    store.put(PROOF, b"proof of the store".to_vec());
    let mut kept: Vec<String> = store
        .names()
        .into_iter()
        .filter(|name| {
            !name.starts_with("feeds/")
                && !name.starts_with("registry/")
                && !name.starts_with("proof/")
                && *name != content_object(&unnamed)
        })
        .collect();
    kept.sort();
    (store, kept)
}

/// Starts the feed of server `ports` and writes one sign of life in it.
async fn sign_of_life(store: &dyn ObjectStore, ports: &Ports) {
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
    assert_eq!(writer.write(vec![alive]).await.failure, None);
}

/// The entries of the archive of `path`, read without limits.
pub(super) fn entries_of(path: &Path) -> Vec<Entry> {
    let bytes = std::fs::read(path).unwrap();
    read_archive(Cursor::new(bytes), |_| u64::MAX).unwrap()
}

/// Writes the archive of `entries` to `path`, as given.
pub(super) fn write_entries(path: &Path, entries: &[Entry]) {
    let bytes = write_archive(Cursor::new(Vec::new()), entries)
        .unwrap()
        .into_inner();
    std::fs::write(path, bytes).unwrap();
}

/// The entries of every object of `store` named in `names`, in that order.
pub(super) fn entries_from(store: &MemoryStore, names: &[String]) -> Vec<Entry> {
    names
        .iter()
        .map(|name| Entry {
            name: name.clone(),
            bytes: store.bytes(name),
        })
        .collect()
}

/// The code and the object of `failure`.
pub(super) fn code_and_object(failure: &ArchiveFailure) -> (&'static str, Option<&str>) {
    (failure.failure.code_text(), failure.object.as_deref())
}
