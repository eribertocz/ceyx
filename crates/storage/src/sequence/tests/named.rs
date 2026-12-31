//! What a step names and where a sequence starts (STO-11.13, STO-9.10), over the examples of the
//! contracts of storage and a store in a folder.

use ceyx_contracts::document::{DocumentLimits, MaxDepth, MaxDocumentBytes, read_open_json_object};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::StepBody;

use super::super::{first_gap, named_contents, write_content};
use super::{Ports, TestFolder, number, sequence, state};
use crate::bundle::{parse_version, store_application};
use crate::removal::CondemnedContent;
use crate::sequence::{ContentName, NewStep, Step, StepHolding, StepRead, WriteOutcome, read_step};
use crate::store::ObjectStore;

/// The parts of a joined day.
const JOINED: &str =
    include_str!("../../../../../contracts/examples/ceyx.activity_joined/three_parts.json");

/// A snapshot of two parts.
const SNAPSHOT: &str =
    include_str!("../../../../../contracts/examples/ceyx.snapshot/two_feeds.json");

/// A step of the work of snapshots, naming the content `9…9`.
const SNAPSHOTS: &str =
    include_str!("../../../../../contracts/examples/ceyx.work_step/snapshots.json");

/// A step of the work of cleaning, naming its list `a…a`.
const CONDEMN: &str =
    include_str!("../../../../../contracts/examples/ceyx.work_step/cleaning_condemn.json");

/// The state of an entry whose draft was restored: its first version `5…5`, its published version
/// `1…1`.
const RESTORED: &str =
    include_str!("../../../../../contracts/examples/ceyx.entry_state/restored_draft.json");

/// Nothing is condemned.
struct NoneCondemned;

impl CondemnedContent for NoneCondemned {
    fn is_condemned(&self, _: &ContentName) -> Result<bool, Failure> {
        Ok(false)
    }
}

/// The digits of the digest of `content`.
fn digits(content: &ContentName) -> String {
    let object = content.object_name().unwrap();
    object.as_str().split('/').nth(1).unwrap().to_owned()
}

/// The first digit of each content `step` names, and its generation.
async fn named(store: &dyn ObjectStore, step: &Step) -> Vec<(String, u32)> {
    named_contents(store, step)
        .await
        .unwrap()
        .iter()
        .map(|content| (digits(content)[..2].to_owned(), content.generation()))
        .collect()
}

/// The first step of the sequence `name` in `store`, whose body is the `contract` `text`.
async fn step_of(
    store: &dyn ObjectStore,
    ports: &Ports,
    name: &str,
    contract: &str,
    text: &str,
) -> Step {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(100_000).unwrap(),
        depth: MaxDepth::new(16).unwrap(),
    };
    let step = NewStep {
        holding: StepHolding::State(StepBody {
            contract: contract.to_owned(),
            contract_version: "1.0.0".to_owned(),
            as_read: read_open_json_object(text.as_bytes(), limits).unwrap(),
        }),
        record_id: None,
        claim: None,
    };
    let written = ports.writer(store).write(&sequence(name), None, step).await;
    match written.unwrap() {
        WriteOutcome::Written(step) => step,
        WriteOutcome::Taken(_) => panic!("the step was taken"),
    }
}

#[tokio::test]
async fn sto_11_13_a_joined_day_names_its_parts_and_a_condemning_step_its_list() {
    let folder = TestFolder::new(40);
    let (store, ports) = (folder.store(), Ports::new(1));
    let joined = "ceyx.activity_joined";
    let step = step_of(&store, &ports, "activity/2026-06-30", joined, JOINED).await;
    let two = |pair: &str, generation| (pair.to_owned(), generation);
    assert_eq!(
        named(&store, &step).await,
        [two("ee", 0), two("ff", 0), two("00", 1)]
    );
    let step = step_of(&store, &ports, "work/cleaning", "ceyx.work_step", CONDEMN).await;
    assert_eq!(named(&store, &step).await, [two("aa", 0)]);
}

#[tokio::test]
async fn sto_11_13_a_snapshot_names_its_parts_and_one_absent_or_no_document_names_nothing_more() {
    let folder = TestFolder::new(41);
    let (store, ports) = (folder.store(), Ports::new(1));
    let snapshot = write_content(&store, SNAPSHOT.as_bytes().to_vec(), 0)
        .await
        .unwrap();
    let text = SNAPSHOTS.replace(&"9".repeat(64), &digits(&snapshot));
    let step = step_of(&store, &ports, "work/snapshots", "ceyx.work_step", &text).await;
    let own = (digits(&snapshot)[..2].to_owned(), 0);
    let two = |pair: &str| (pair.to_owned(), 0);
    assert_eq!(
        named(&store, &step).await,
        [own.clone(), two("bb"), two("cc")]
    );
    store
        .delete(&snapshot.object_name().unwrap())
        .await
        .unwrap();
    assert_eq!(named(&store, &step).await, [own]);
    let other = write_content(&store, b"no snapshot".to_vec(), 0)
        .await
        .unwrap();
    let text = SNAPSHOTS.replace(&"9".repeat(64), &digits(&other));
    let step = step_of(&store, &ports, "work/other", "ceyx.work_step", &text).await;
    assert_eq!(named(&store, &step).await.len(), 1);
}

#[tokio::test]
async fn sto_11_13_sto_11_7_a_step_of_bundles_names_the_lists_and_every_file_of_them() {
    let folder = TestFolder::new(42);
    let (store, ports) = (folder.store(), Ports::new(1));
    let files: Vec<(String, Vec<u8>)> = [("index.html", "page"), ("assets/a.js", "script")]
        .iter()
        .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()))
        .collect();
    let version = parse_version("0.3.0").unwrap();
    store_application(&ports.writer(&store), &NoneCondemned, version, &files)
        .await
        .unwrap();
    let bundles = sequence("bundles");
    let StepRead::Found(step) = read_step(&store, &bundles, number(1)).await.unwrap() else {
        panic!("no step of bundles");
    };
    let contents = named_contents(&store, &step).await.unwrap();
    assert_eq!(contents.len(), 3, "the list and its two files");
    for (_, bytes) in files {
        assert!(contents.contains(&write_content(&store, bytes, 0).await.unwrap()));
    }
}

#[tokio::test]
async fn sto_11_13_only_the_sequences_cleaning_shortens_start_after_step_1() {
    let numbers = [number(4), number(5), number(7)];
    for name in ["registry", "feeds/one", "work/snapshots"] {
        assert_eq!(first_gap(&sequence(name), &numbers, None), Some(number(6)));
        assert_eq!(first_gap(&sequence(name), &numbers[..2], None), None);
    }
    let draft = sequence("drafts/d_one");
    assert_eq!(first_gap(&draft, &numbers, None), Some(number(1)));
    assert_eq!(first_gap(&sequence("bundles"), &numbers, None), None);
    let folder = TestFolder::new(43);
    let (store, ports) = (folder.store(), Ports::new(1));
    let written = ports.writer(&store).write(&draft, None, state("one")).await;
    let WriteOutcome::Written(open) = written.unwrap() else {
        panic!("the step was taken");
    };
    assert_eq!(first_gap(&draft, &numbers, Some(&open)), Some(number(1)));
}

#[tokio::test]
async fn sto_11_13_con_48_6_a_state_names_its_first_version_its_published_one_and_its_draft() {
    let folder = TestFolder::new(44);
    let (store, ports) = (folder.store(), Ports::new(1));
    let draft = format!(
        "\"generation\": 2,\n      \"sha256\": \"{}\"",
        "8".repeat(64)
    );
    let (before, after) = RESTORED.split_once("\"draft\"").unwrap();
    let same = format!(
        "\"generation\": 0,\n      \"sha256\": \"{}\"",
        "5".repeat(64)
    );
    let text = format!("{before}\"draft\"{}", after.replacen(&same, &draft, 1));
    let entry = "entries/d_sales_overview";
    let step = step_of(&store, &ports, entry, "ceyx.entry_state", &text).await;
    let two = |pair: &str, generation| (pair.to_owned(), generation);
    let expected = [two("55", 0), two("11", 0), two("88", 2)];
    assert_eq!(named(&store, &step).await, expected);
}
