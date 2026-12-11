//! Reading and checking a step (STO-3.7, CON-37.1, CON-37.2, CON-37.3, CON-37.5, CON-37.6).

use ceyx_contracts::document::{Node, SafeInteger, canonical_bytes};
use ceyx_contracts::generated::write_step;

use super::fake_store::FakeStore;
use super::{
    Ports, TestFolder, body, changed_example, code, number, parse_step, published, published_files,
    sequence, written,
};
use crate::sequence::checked::checksum_of;
use crate::sequence::{NewStep, StepHolding, StepPlace, StepRead, read_step};
use crate::store::{ObjectStore, ReadOutcome};

/// The object name of step `step` of `name`.
fn step_name(name: &str, step: u64) -> String {
    sequence(name)
        .step_object(number(step))
        .unwrap()
        .as_str()
        .to_owned()
}

/// The code of reading step `step` of `name` from `store`.
async fn read_code(store: &FakeStore, name: &str, step: u64) -> &'static str {
    let failure = read_step(store, &sequence(name), number(step))
        .await
        .unwrap_err();
    code(&failure)
}

#[tokio::test]
async fn sto_3_7_con_37_1_con_37_2_a_step_written_is_read_with_every_field_as_given() {
    let folder = TestFolder::new(2);
    let store = folder.store();
    let ports = Ports::new(1);
    let items = sequence("items/a");
    let step = NewStep {
        holding: StepHolding::State(body(vec![("label", Node::Text("Sales".to_owned()))])),
        record_id: Some("record-1".to_owned()),
        claim: Some(StepPlace {
            sequence: sequence("claims/5d2e"),
            number: number(4),
        }),
    };
    let outcome = ports.writer(&store).write(&items, None, step.clone()).await;
    let mine = written(outcome.unwrap());
    let StepRead::Found(read) = read_step(&store, &items, number(1)).await.unwrap() else {
        panic!("absent");
    };
    assert_eq!(read, mine);
    let document = read.document();
    assert_eq!(document.sequence, "items/a");
    assert_eq!(document.number, SafeInteger::new(1).unwrap());
    assert_eq!(document.at.as_str(), "2026-12-10T09:00:12.500Z");
    assert_eq!(document.server, ports.server);
    assert_eq!(document.contract_version, "1.0.0");
    assert_eq!(document.record_id.as_deref(), Some("record-1"));
    let claim = document.claim.as_ref().unwrap();
    assert_eq!(
        (claim.sequence.as_str(), claim.number.get()),
        ("claims/5d2e", 4)
    );
    let StepHolding::State(given) = step.holding else {
        panic!("not a state");
    };
    assert_eq!(document.body.as_ref(), Some(&given));
    let tree = write_step(document);
    assert_eq!(checksum_of(&tree), document.checksum.as_str());
    let object = items.step_object(number(1)).unwrap();
    let stored = store.read(&object, 1_000_000).await.unwrap();
    assert_eq!(stored, ReadOutcome::Found(canonical_bytes(&tree)));
}

#[tokio::test]
async fn con_37_3_every_example_is_read_and_written_again_to_the_same_bytes() {
    let store = FakeStore::default();
    let examples = published_files(&published("examples"));
    assert_eq!(examples.len(), 2);
    for (file, bytes) in examples {
        let (tree, document) = parse_step(&bytes);
        let step = u64::try_from(document.number.get()).unwrap();
        store.put(&step_name(&document.sequence, step), bytes);
        let read = read_step(&store, &sequence(&document.sequence), number(step)).await;
        let StepRead::Found(read) = read.unwrap() else {
            panic!("{file} absent");
        };
        assert_eq!(read.document(), &document, "{file}");
        assert_eq!(checksum_of(&tree), document.checksum.as_str(), "{file}");
        let again = canonical_bytes(&write_step(read.document()));
        assert_eq!(again, canonical_bytes(&tree), "{file}");
    }
}

#[tokio::test]
async fn con_37_3_an_example_with_one_byte_of_at_changed_is_corrupt() {
    let store = FakeStore::default();
    for (file, bytes) in published_files(&published("examples")) {
        let (_, document) = parse_step(&bytes);
        let text = String::from_utf8(bytes).unwrap();
        let at = document.at.as_str();
        let last_digit = at.len() - 2;
        let changed_digit = if &at[last_digit..=last_digit] == "0" {
            "1"
        } else {
            "0"
        };
        let changed_at = format!("{}{changed_digit}Z", &at[..last_digit]);
        let changed = text.replacen(at, &changed_at, 1);
        assert_ne!(changed, text, "{file}");
        let step = u64::try_from(document.number.get()).unwrap();
        store.put(&step_name(&document.sequence, step), changed.into_bytes());
        let found = read_code(&store, &document.sequence, step).await;
        assert_eq!(found, "CYX_STO_CORRUPT", "{file}");
    }
}

#[tokio::test]
async fn con_37_3_a_step_numbered_7_stored_as_step_8_is_corrupt() {
    let store = FakeStore::default();
    let bytes = std::fs::read(published("examples").join("void_of_an_announcement.json")).unwrap();
    let (tree, document) = parse_step(&bytes);
    let seven = changed_example(
        &tree,
        "number",
        &Node::Integer(SafeInteger::new(7).unwrap()),
    );
    store.put(&step_name(&document.sequence, 8), seven.clone());
    assert_eq!(
        read_code(&store, &document.sequence, 8).await,
        "CYX_STO_CORRUPT"
    );
    store.put(&step_name(&document.sequence, 7), seven);
    let read = read_step(&store, &sequence(&document.sequence), number(7)).await;
    assert!(matches!(read.unwrap(), StepRead::Found(_)));
}

#[tokio::test]
async fn con_37_5_every_file_of_the_test_kit_read_as_a_step_is_corrupt() {
    let store = FakeStore::default();
    let kit = published_files(&published("test-kit"));
    assert_eq!(kit.len(), 6);
    for (file, bytes) in kit {
        store.put(&step_name("items/0f3a", 8), bytes);
        assert_eq!(
            read_code(&store, "items/0f3a", 8).await,
            "CYX_STO_CORRUPT",
            "{file}"
        );
    }
}

#[tokio::test]
async fn con_37_6_a_stored_step_of_5_000_001_bytes_is_corrupt() {
    let store = FakeStore::default();
    let mut bytes =
        std::fs::read(published("examples").join("void_of_an_announcement.json")).unwrap();
    bytes.resize(5_000_001, b' ');
    store.put(&step_name("items/0f3a", 8), bytes);
    assert_eq!(read_code(&store, "items/0f3a", 8).await, "CYX_STO_CORRUPT");
}

#[tokio::test]
async fn con_37_3_a_step_that_is_not_there_is_absent() {
    let store = FakeStore::default();
    let read = read_step(&store, &sequence("items/a"), number(1)).await;
    assert_eq!(read.unwrap(), StepRead::Absent);
}

#[tokio::test]
async fn con_37_1_the_object_of_a_written_step_holds_exactly_its_canonical_bytes() {
    let folder = TestFolder::new(5);
    let store = folder.store();
    let ports = Ports::new(1);
    let items = sequence("items/a");
    let outcome = ports
        .writer(&store)
        .write(&items, None, super::state("1"))
        .await;
    let mine = written(outcome.unwrap());
    let object = items.step_object(number(1)).unwrap();
    let ReadOutcome::Found(raw) = store.read(&object, 5_000_000).await.unwrap() else {
        panic!("absent");
    };
    let canonical = canonical_bytes(&write_step(mine.document()));
    assert_eq!(raw, canonical);
    assert_eq!(raw.first(), Some(&b'{'));
    assert_eq!(raw.last(), Some(&b'}'));
}
