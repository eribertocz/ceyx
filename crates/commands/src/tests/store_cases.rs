//! Stores built in a local folder with the writers of `ceyx-storage`, for the tests of
//! `ceyx storage check` (ADM-7.9).

use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, Randomness, ScriptedRandomness, WallTime};
use ceyx_contracts::document::{ContractName, Node, SafeInteger};
use ceyx_contracts::generated::{Identity, StepBody, Uuid};
use ceyx_storage::feed::{ContractRead, FeedRecord, FeedWriter, Layout, Version};
use ceyx_storage::sequence::{
    ContentName, NewStep, SequenceName, Step, StepHolding, StepNumber, StepWriter, WriteOutcome,
    write_content,
};
use ceyx_storage::store::{FolderUse, LocalFolder, ObjectName, ObjectStore};

use super::START_NANOSECONDS;

/// The draft with a gap of the tests.
pub(super) const GAPPED: &str = "drafts/d_gap";

/// The draft without its snapshot of the tests.
pub(super) const UNNAMED: &str = "drafts/d_lost";

/// Runs `work` to its end on a runtime of its own.
pub(super) fn block<T>(work: impl Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(work)
}

/// A store in the local folder `path`, with its ports, for the writers of the tests.
pub(super) struct TestStore {
    /// The folder, opened for a command.
    pub(super) folder: LocalFolder,
    /// The root of the folder.
    root: PathBuf,
    /// The clock of the writers.
    clock: ManualClock,
    /// The randomness of the writers.
    randomness: Arc<dyn Randomness>,
}

impl TestStore {
    /// The store of the folder `path`, its writers' clock `seconds_before` the clock of the
    /// commands.
    pub(super) fn open(path: &Path, seconds_before: u64) -> Self {
        let bytes = (0..120_000_u32)
            .map(|index| u8::try_from((index * 7 + 13) % 251).unwrap())
            .collect();
        let randomness: Arc<dyn Randomness> = Arc::new(ScriptedRandomness::new(bytes));
        let start = START_NANOSECONDS - i128::from(seconds_before) * 1_000_000_000;
        Self {
            folder: LocalFolder::open(path, Arc::clone(&randomness), FolderUse::Command).unwrap(),
            root: path.to_path_buf(),
            clock: ManualClock::new(WallTime::from_unix_nanoseconds(start)),
            randomness,
        }
    }

    /// Every name of the store, sorted.
    pub(super) fn names(&self) -> Vec<String> {
        block(self.folder.list(""))
            .unwrap()
            .iter()
            .map(|name| name.as_str().to_owned())
            .collect()
    }

    /// Every name of the store with the bytes of its object.
    pub(super) fn contents(&self) -> Vec<(String, Vec<u8>)> {
        self.names()
            .into_iter()
            .map(|name| {
                let bytes = std::fs::read(self.root.join(&name)).unwrap();
                (name, bytes)
            })
            .collect()
    }

    /// Writes content holding `label` and answers its name.
    pub(super) fn content(&self, label: &str) -> ContentName {
        block(write_content(&self.folder, label.as_bytes().to_vec(), 0)).unwrap()
    }

    /// Writes a draft `sequence` of `count` steps; the steps of `snapshots` name the content
    /// given with them.
    pub(super) fn draft(&self, sequence: &str, count: u64, snapshots: &[(u64, &ContentName)]) {
        let sequence = SequenceName::new(sequence).unwrap();
        let writer = self.writer();
        let mut last: Option<Step> = None;
        for number in 1..=count {
            let snapshot = snapshots
                .iter()
                .find_map(|(at, name)| (*at == number).then_some(*name));
            let step = NewStep {
                holding: StepHolding::Change(edit_body(snapshot)),
                record_id: None,
                claim: None,
            };
            let WriteOutcome::Written(step) =
                block(writer.write(&sequence, last.as_ref(), step)).unwrap()
            else {
                panic!("taken");
            };
            last = Some(step);
        }
    }

    /// Writes step 1 of the layout sequence, a state naming `layout` (STO-11.15, CON-42.1).
    pub(super) fn layout(&self, layout: i64) {
        self.state(
            "layout",
            body_of(
                "ceyx.layout",
                vec![("layout", Node::Integer(SafeInteger::new(layout).unwrap()))],
            ),
        );
    }

    /// Writes step 1 of `sequence`, a state holding `body`.
    pub(super) fn state(&self, sequence: &str, body: StepBody) {
        let sequence = SequenceName::new(sequence).unwrap();
        let step = NewStep {
            holding: StepHolding::State(body),
            record_id: None,
            claim: None,
        };
        let outcome = block(self.writer().write(&sequence, None, step)).unwrap();
        assert!(matches!(outcome, WriteOutcome::Written(_)));
    }

    /// The writer of steps of the tests.
    fn writer(&self) -> StepWriter<'_> {
        StepWriter {
            store: &self.folder,
            clock: &self.clock,
            randomness: self.randomness.as_ref(),
            server: Uuid::parse("01938f2a-0000-7000-8000-000000000001").unwrap(),
        }
    }

    /// A store holding a draft of 3 steps whose step 2 names a snapshot, and layout 1: a
    /// store a backup keeps whole.
    pub(super) fn kept(&self) {
        let snapshot = self.content("a kept version");
        self.draft("drafts/d_kept", 3, &[(2, &snapshot)]);
        self.layout(1);
    }

    /// Deletes the object `name`.
    pub(super) fn remove(&self, name: &str) {
        block(self.folder.delete(&ObjectName::new(name).unwrap())).unwrap();
    }

    /// Changes the byte at `index` of the object `name`.
    pub(super) fn alter(&self, name: &str, index: usize) {
        let path = self.root.join(name);
        let mut bytes = std::fs::read(&path).unwrap();
        bytes[index] ^= 0x01;
        std::fs::write(&path, bytes).unwrap();
    }

    /// Starts a feed and writes one sign of life in it, at the time of the writers' clock.
    pub(super) fn sign_of_life(&self) {
        let version = Version::parse("0.1.0").unwrap();
        block(async {
            let mut writer = FeedWriter::start(
                &self.folder,
                &self.clock,
                self.randomness.as_ref(),
                version.clone(),
            )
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
        });
        self.clock.advance(Duration::from_secs(1));
    }

    /// The store of storage test case 29: a draft of 5 steps without step 3, a draft of 4
    /// steps whose step 2 names an absent snapshot, and a content object with one byte changed.
    /// Answers the damaged content object and the steps a restore would drop, sorted.
    pub(super) fn case_29(&self) -> (String, Vec<String>) {
        let first = self.content("first version");
        let lost = self.content("version before 2");
        let damaged = self.content("a damaged one");
        self.draft(GAPPED, 5, &[]);
        self.draft(UNNAMED, 4, &[(1, &first), (2, &lost)]);
        self.remove(&step_object(GAPPED, 3));
        self.remove(&content_object(&lost));
        self.alter(&content_object(&damaged), 1);
        let mut dropped = vec![
            step_object(GAPPED, 4),
            step_object(GAPPED, 5),
            step_object(UNNAMED, 2),
            step_object(UNNAMED, 3),
            step_object(UNNAMED, 4),
        ];
        dropped.sort();
        (content_object(&damaged), dropped)
    }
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

/// The identity `sha256:` and the hexadecimal digits of `digest`.
fn identity_of(digest: [u8; 32]) -> String {
    digest.iter().fold(String::from("sha256:"), |text, byte| {
        text + &format!("{byte:02x}")
    })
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

/// A body of `contract` of version 1.0.0 holding `fields` besides its envelope.
pub(super) fn body_of(contract: &str, fields: Vec<(&str, Node)>) -> StepBody {
    let mut properties = vec![
        ("contract", text(contract)),
        ("contract_version", text("1.0.0")),
    ];
    properties.extend(fields);
    StepBody {
        contract: contract.to_owned(),
        contract_version: "1.0.0".to_owned(),
        as_read: object(properties),
    }
}

/// The body of a step of a draft: an edit as stored (CON-5.22), naming `snapshot` when given.
pub(super) fn edit_body(snapshot: Option<&ContentName>) -> StepBody {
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
