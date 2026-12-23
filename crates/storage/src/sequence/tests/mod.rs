//! The tests of content and sequences (STO-3.1 to STO-3.11, CON-37), one file per part.

mod content;
mod end;
pub(crate) mod fake_store;
mod named;
mod names;
mod principles;
mod read;
mod write;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ceyx_clock_and_randomness::{ManualClock, Randomness, ScriptedRandomness, WallTime};
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, Node,
    canonical_bytes, read_document,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{StepBody, StepDocument, Uuid, read_step as read_step_document};
use ceyx_text::normalization::is_nfc;

use super::checked::checksum_of;
use super::{
    NewStep, SequenceName, Step, StepHolding, StepNumber, StepPlace, StepWriter, WriteOutcome,
};
use crate::store::{FolderUse, LocalFolder, ObjectStore};

/// 2026-12-10T09:00:12.500Z in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_212_500_000_000;

/// A folder under the temporary directory, named by the process and the number of its test,
/// removed when dropped.
pub(super) struct TestFolder(PathBuf);

impl TestFolder {
    /// A new, empty folder for the test numbered `number`.
    pub(super) fn new(number: u32) -> Self {
        let path = std::env::temp_dir().join(format!(
            "ceyx-storage-sequence-{}-{number}",
            std::process::id()
        ));
        if path.exists() {
            std::fs::remove_dir_all(&path).unwrap();
        }
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    /// The folder opened as a store.
    pub(super) fn store(&self) -> LocalFolder {
        let randomness: Arc<dyn Randomness> = Arc::new(randomness(99));
        LocalFolder::open(&self.0, randomness, FolderUse::Command).unwrap()
    }
}

impl Drop for TestFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Randomness with enough scripted bytes for thousands of identifiers, from `seed`.
pub(super) fn randomness(seed: u32) -> ScriptedRandomness {
    let bytes = (0..120_000_u32)
        .map(|index| u8::try_from((index * 7 + seed * 13) % 251).unwrap())
        .collect();
    ScriptedRandomness::new(bytes)
}

/// The clock and randomness ports and the feed identity of one test server.
pub(super) struct Ports {
    /// The clock.
    pub(super) clock: ManualClock,
    /// The randomness.
    pub(super) randomness: ScriptedRandomness,
    /// The feed identity.
    pub(super) server: Uuid,
}

impl Ports {
    /// The ports of server `seed`: the start clock and randomness of `seed`.
    pub(super) fn new(seed: u32) -> Self {
        Self {
            clock: ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS)),
            randomness: randomness(seed),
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

/// The sequence `text`.
pub(super) fn sequence(text: &str) -> SequenceName {
    SequenceName::new(text).unwrap()
}

/// The step number `number`.
pub(super) fn number(number: u64) -> StepNumber {
    StepNumber::new(number).unwrap()
}

/// A body of `ceyx.entry`, with the fields `more` besides its envelope.
pub(super) fn body(more: Vec<(&str, Node)>) -> StepBody {
    let mut properties = vec![
        ("contract".to_owned(), Node::Text("ceyx.entry".to_owned())),
        (
            "contract_version".to_owned(),
            Node::Text("1.0.0".to_owned()),
        ),
    ];
    properties.extend(more.into_iter().map(|(name, node)| (name.to_owned(), node)));
    StepBody {
        contract: "ceyx.entry".to_owned(),
        contract_version: "1.0.0".to_owned(),
        as_read: Node::Object(properties),
    }
}

/// A step holding the state `label`.
pub(super) fn state(label: &str) -> NewStep {
    NewStep {
        holding: StepHolding::State(body(vec![("label", Node::Text(label.to_owned()))])),
        record_id: None,
        claim: None,
    }
}

/// A void step settling step `settled` of `settled_sequence`.
pub(super) fn void(settled_sequence: &str, settled: u64) -> NewStep {
    NewStep {
        holding: StepHolding::Void(StepPlace {
            sequence: sequence(settled_sequence),
            number: number(settled),
        }),
        record_id: None,
        claim: None,
    }
}

/// The step of `outcome`, which must be written.
pub(super) fn written(outcome: WriteOutcome) -> Step {
    match outcome {
        WriteOutcome::Written(step) => step,
        WriteOutcome::Taken(step) => panic!("taken: {step:?}"),
    }
}

/// Writes `steps` in `sequence` after `after` with `ports`, and answers the last one written.
pub(super) async fn write_steps(
    store: &dyn ObjectStore,
    ports: &Ports,
    name: &SequenceName,
    after: Option<Step>,
    steps: Vec<NewStep>,
) -> Option<Step> {
    let mut last = after;
    for step in steps {
        let outcome = ports.writer(store).write(name, last.as_ref(), step).await;
        last = Some(written(outcome.unwrap()));
    }
    last
}

/// The code of `failure`.
pub(super) fn code(failure: &Failure) -> &'static str {
    failure.code_text()
}

/// The folder of the published files of `ceyx.step` under `contracts/`, `examples` or
/// `test-kit`.
pub(super) fn published(kind: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../contracts")
        .join(kind)
        .join("ceyx.step")
}

/// Every published file of `folder` whose name ends in `.json`, but `expected.json`, with its
/// name and bytes, sorted by name.
pub(super) fn published_files(folder: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .map(|path| {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            (name, std::fs::read(path).unwrap())
        })
        .filter(|(name, _)| name != "expected.json")
        .collect();
    files.sort();
    files
}

/// The tree and the typed document of a valid step `bytes`, read without the step reader.
pub(super) fn parse_step(bytes: &[u8]) -> (Node, StepDocument) {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(5_000_000).unwrap(),
        depth: MaxDepth::new(32).unwrap(),
    };
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    let read = read_document(bytes, ContractName::Step, &versions, limits, &is_nfc).unwrap();
    let document = read_step_document(&read).unwrap();
    (read.tree().clone(), document)
}

/// `tree` with its root property `name` set to `value`, and its checksum computed again: a
/// published example changed.
pub(super) fn changed_example(tree: &Node, name: &str, value: &Node) -> Vec<u8> {
    let Node::Object(properties) = tree else {
        panic!("not an object");
    };
    let mut properties: Vec<(String, Node)> = properties
        .iter()
        .map(|(property, old)| {
            let new = if property == name {
                value.clone()
            } else {
                old.clone()
            };
            (property.clone(), new)
        })
        .collect();
    let checksum = checksum_of(&Node::Object(properties.clone()));
    for (property, node) in &mut properties {
        if property == "checksum" {
            *node = Node::Text(checksum.clone());
        }
    }
    canonical_bytes(&Node::Object(properties))
}
