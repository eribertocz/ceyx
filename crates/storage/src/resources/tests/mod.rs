//! The tests of the resources sequence (STO-2.3, CON-47.1), with the fake store of the
//! sequences.

use std::path::{Path, PathBuf};

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::document::{
    DocumentLimits, MaxDepth, MaxDocumentBytes, Node, read_json_object,
};
use ceyx_contracts::generated::{StepBody, StepKind, Uuid};

use super::{BrandResources, RESOURCES_SEQUENCE, read_resources, write_resources};
use crate::sequence::tests::fake_store::{FakeStore, ScriptedCreate};
use crate::sequence::{
    ContentName, NewStep, SequenceName, Step, StepHolding, StepNumber, StepRead, StepWriter,
    read_step,
};
use crate::store::{ObjectStore, corrupt};

/// 2026-12-10T09:00:12.500Z in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_212_500_000_000;

/// The clock and randomness ports and the feed identity of one test server.
struct Ports {
    /// The clock.
    clock: ManualClock,
    /// The randomness.
    randomness: ScriptedRandomness,
    /// The feed identity.
    server: Uuid,
}

impl Ports {
    /// The ports of server `seed`.
    fn new(seed: u32) -> Self {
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
    fn writer<'a>(&'a self, store: &'a dyn ObjectStore) -> StepWriter<'a> {
        StepWriter {
            store,
            clock: &self.clock,
            randomness: &self.randomness,
            server: self.server.clone(),
        }
    }
}

/// The content name of digest `byte` repeated, generation 0.
fn name(byte: u8) -> ContentName {
    ContentName::new([byte; 32], 0).unwrap()
}

/// A brand of a light logo `light` and the typefaces `typefaces`.
fn brand(light: u8, typefaces: &[u8]) -> BrandResources {
    BrandResources {
        logo_light: Some(name(light)),
        logo_dark: None,
        typefaces: typefaces.iter().copied().map(name).collect(),
    }
}

/// Every step of the resources sequence of `store`, in order.
async fn steps_of(store: &dyn ObjectStore) -> Vec<Step> {
    let sequence = SequenceName::new(RESOURCES_SEQUENCE).unwrap();
    let mut steps = Vec::new();
    let mut number = StepNumber::FIRST;
    while let StepRead::Found(step) = read_step(store, &sequence, number).await.unwrap() {
        steps.push(step);
        number = number.next().unwrap();
    }
    steps
}

/// The code of `failure`.
fn code_of(failure: &ceyx_contracts::error::Failure) -> &str {
    failure.code_text()
}

/// Writes `body` as a state step of the resources sequence of `store`, after `after`.
async fn put_state(store: &dyn ObjectStore, after: Option<&Step>, body: StepBody) {
    let ports = Ports::new(50);
    let step = NewStep {
        holding: StepHolding::State(body),
        record_id: None,
        claim: None,
    };
    let sequence = SequenceName::new(RESOURCES_SEQUENCE).unwrap();
    ports
        .writer(store)
        .write(&sequence, after, step)
        .await
        .unwrap();
}

/// The step body of the tree `tree`, a `ceyx.resources` of version 1.0.0.
fn raw_body(tree: Node) -> StepBody {
    StepBody {
        contract: "ceyx.resources".to_owned(),
        contract_version: "1.0.0".to_owned(),
        as_read: tree,
    }
}

/// The published files of `ceyx.resources` under `contracts/<kind>`, but `expected.json`.
fn published(kind: &str) -> Vec<PathBuf> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../contracts")
        .join(kind)
        .join("ceyx.resources");
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.file_name().is_some_and(|name| name != "expected.json"))
        .collect();
    files.sort();
    files
}

/// The tree of the JSON file `path`.
fn tree_of(path: &Path) -> Node {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(5_000_000).unwrap(),
        depth: MaxDepth::new(32).unwrap(),
    };
    read_json_object(&std::fs::read(path).unwrap(), limits).unwrap()
}

#[tokio::test]
async fn sto_2_3_an_empty_resources_sequence_has_no_brand_and_reading_writes_nothing() {
    let store = FakeStore::default();
    let read = read_resources(&store).await.unwrap();
    assert_eq!(read.brand(), None);
    assert!(store.take_sent().is_empty());
}

#[tokio::test]
async fn con_47_1_the_whole_list_is_a_state_step_read_back_the_same() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let written = BrandResources {
        logo_light: Some(name(1)),
        logo_dark: Some(ContentName::new([2; 32], 7).unwrap()),
        typefaces: vec![name(3), name(4), name(5), name(6)],
    };
    let read = read_resources(&store).await.unwrap();
    write_resources(&ports.writer(&store), read, &written)
        .await
        .unwrap();
    let steps = steps_of(&store).await;
    assert_eq!(steps.len(), 1);
    assert_eq!(steps[0].document().kind, StepKind::State);
    assert_eq!(steps[0].document().server, ports.server);
    assert_eq!(
        steps[0].document().body.as_ref().unwrap().contract,
        "ceyx.resources"
    );
    assert_eq!(
        read_resources(&store).await.unwrap().brand(),
        Some(&written)
    );
}

#[tokio::test]
async fn adm_7_13_a_step_is_created_only_when_the_list_differs_from_the_last_step() {
    let store = FakeStore::default();
    let ports = Ports::new(2);
    let first = brand(1, &[3]);
    let read = read_resources(&store).await.unwrap();
    write_resources(&ports.writer(&store), read, &first)
        .await
        .unwrap();
    store.take_sent();
    let read = read_resources(&store).await.unwrap();
    write_resources(&ports.writer(&store), read, &first)
        .await
        .unwrap();
    assert!(store.take_sent().is_empty());
    assert_eq!(steps_of(&store).await.len(), 1);
    let second = brand(1, &[3, 4]);
    let read = read_resources(&store).await.unwrap();
    write_resources(&ports.writer(&store), read, &second)
        .await
        .unwrap();
    let steps = steps_of(&store).await;
    assert_eq!(steps.len(), 2);
    assert_eq!(read_resources(&store).await.unwrap().brand(), Some(&second));
}

#[tokio::test]
async fn sto_3_3_a_step_another_server_took_with_the_same_list_ends_the_write() {
    let store = FakeStore::default();
    let (first, second) = (Ports::new(3), Ports::new(4));
    let listed = brand(1, &[]);
    let stale = read_resources(&store).await.unwrap();
    let read = read_resources(&store).await.unwrap();
    write_resources(&first.writer(&store), read, &listed)
        .await
        .unwrap();
    write_resources(&second.writer(&store), stale, &listed)
        .await
        .unwrap();
    let steps = steps_of(&store).await;
    assert_eq!(steps.len(), 1);
    assert_eq!(steps[0].document().server, first.server);
}

#[tokio::test]
async fn sto_3_3_a_step_another_server_took_with_another_list_is_followed_by_this_list() {
    let store = FakeStore::default();
    let (first, second) = (Ports::new(5), Ports::new(6));
    let stale = read_resources(&store).await.unwrap();
    let read = read_resources(&store).await.unwrap();
    write_resources(&first.writer(&store), read, &brand(1, &[]))
        .await
        .unwrap();
    write_resources(&second.writer(&store), stale, &brand(2, &[]))
        .await
        .unwrap();
    let steps = steps_of(&store).await;
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[1].document().server, second.server);
    assert_eq!(
        read_resources(&store).await.unwrap().brand(),
        Some(&brand(2, &[]))
    );
}

#[tokio::test]
async fn con_47_1_the_examples_are_read() {
    let files = published("examples");
    assert_eq!(files.len(), 2);
    for path in &files {
        let store = FakeStore::default();
        put_state(&store, None, raw_body(tree_of(path))).await;
        let read = read_resources(&store).await.unwrap();
        assert!(read.brand().is_some(), "{}", path.display());
    }
}

#[tokio::test]
async fn con_47_1_each_file_of_the_test_kit_as_the_body_of_a_step_is_corrupt() {
    let files = published("test-kit");
    assert_eq!(files.len(), 4);
    for path in &files {
        let store = FakeStore::default();
        put_state(&store, None, raw_body(tree_of(path))).await;
        let failure = read_resources(&store).await.unwrap_err();
        assert_eq!(code_of(&failure), code_of(&corrupt()), "{}", path.display());
    }
}

#[tokio::test]
async fn con_47_1_more_than_four_typefaces_are_not_written() {
    let store = FakeStore::default();
    let ports = Ports::new(7);
    let read = read_resources(&store).await.unwrap();
    let failure = write_resources(&ports.writer(&store), read, &brand(1, &[2, 3, 4, 5, 6]))
        .await
        .unwrap_err();
    assert_eq!(code_of(&failure), "CYX_INTERNAL");
    assert!(store.take_sent().is_empty());
}

#[tokio::test]
async fn con_47_1_a_state_whose_body_is_of_another_contract_is_corrupt() {
    for path in published("examples") {
        let store = FakeStore::default();
        let mut body = raw_body(tree_of(&path));
        body.contract = "ceyx.layout".to_owned();
        put_state(&store, None, body).await;
        let failure = read_resources(&store).await.unwrap_err();
        assert_eq!(code_of(&failure), code_of(&corrupt()), "{}", path.display());
    }
}

#[tokio::test]
async fn con_47_1_a_last_step_that_is_a_change_is_corrupt() {
    let store = FakeStore::default();
    let step = NewStep {
        holding: StepHolding::Change(raw_body(tree_of(&published("examples")[0]))),
        record_id: None,
        claim: None,
    };
    let sequence = SequenceName::new(RESOURCES_SEQUENCE).unwrap();
    Ports::new(51)
        .writer(&store)
        .write(&sequence, None, step)
        .await
        .unwrap();
    let failure = read_resources(&store).await.unwrap_err();
    assert_eq!(code_of(&failure), code_of(&corrupt()));
}

#[tokio::test]
async fn sto_2_3_a_damaged_last_step_fails_the_read_and_the_write() {
    let store = FakeStore::default();
    let ports = Ports::new(8);
    let read = read_resources(&store).await.unwrap();
    write_resources(&ports.writer(&store), read, &brand(1, &[]))
        .await
        .unwrap();
    for name in store.names() {
        store.put(&name, b"not a step".to_vec());
    }
    let failure = read_resources(&store).await.unwrap_err();
    assert_eq!(code_of(&failure), code_of(&corrupt()));
}

#[tokio::test]
async fn sto_2_3_a_write_the_store_never_settles_fails() {
    let store = FakeStore::default();
    let ports = Ports::new(9);
    let read = read_resources(&store).await.unwrap();
    store.script(&[ScriptedCreate::UnclearWithoutWrite; 8]);
    let outcome = write_resources(&ports.writer(&store), read, &brand(1, &[])).await;
    assert!(outcome.is_err());
}
