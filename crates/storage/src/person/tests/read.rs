//! Reading a person's record from its sequence (CON-19.9).

use ceyx_contracts::document::{Node, SafeInteger};
use ceyx_contracts::generated::StepBody;

use super::{Ports, first_record, person_sequence};
use crate::person::{change_person, read_person};
use crate::sequence::tests::fake_store::FakeStore;
use crate::sequence::{NewStep, StepHolding, WriteOutcome};

/// A sequence with no step holds no record yet: no state to change on.
#[tokio::test]
async fn con_19_9_a_sequence_without_steps_holds_no_record() {
    let store = FakeStore::default();
    let held = read_person(&store, &person_sequence()).await.unwrap();
    assert_eq!(held.last(), None);
    assert_eq!(held.record(), None);
}

/// The record read is the one the last change wrote, with its step as the state read.
#[tokio::test]
async fn con_19_9_the_record_read_is_the_last_one_written() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let empty = read_person(&store, &person_sequence()).await.unwrap();
    let written = change_person(
        &ports.writer(&store),
        &person_sequence(),
        &empty,
        &first_record(),
    )
    .await
    .unwrap();
    let read = read_person(&store, &person_sequence()).await.unwrap();
    assert_eq!(read, written);
    assert_eq!(read.record(), Some(&first_record()));
}

/// A state step that does not hold a `ceyx.person` is a damaged record.
#[tokio::test]
async fn con_19_9_a_state_of_another_contract_is_corrupt() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let tree = Node::Object(
        [
            ("contract".to_owned(), Node::Text("ceyx.layout".to_owned())),
            (
                "contract_version".to_owned(),
                Node::Text("1.0.0".to_owned()),
            ),
            (
                "layout".to_owned(),
                Node::Integer(SafeInteger::new(1).unwrap()),
            ),
        ]
        .into_iter()
        .collect(),
    );
    let step = NewStep {
        holding: StepHolding::State(StepBody {
            contract: "ceyx.layout".to_owned(),
            contract_version: "1.0.0".to_owned(),
            as_read: tree,
        }),
        record_id: None,
        claim: None,
    };
    let outcome = ports
        .writer(&store)
        .write(&person_sequence(), None, step)
        .await
        .unwrap();
    assert!(matches!(outcome, WriteOutcome::Written(_)));
    let failure = read_person(&store, &person_sequence()).await.unwrap_err();
    assert_eq!(failure.code_text(), "CYX_STO_CORRUPT");
}
