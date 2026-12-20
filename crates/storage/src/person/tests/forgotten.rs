//! A forgotten person: the last step `forgotten`, and the person gone from it on (CON-61,
//! STO-9.4).

use ceyx_contracts::generated::EndReason;

use super::{Ports, first_record, person_sequence};
use crate::person::{change_person, forget_person, read_person};
use crate::removal::end_reason_of;
use crate::sequence::tests::fake_store::FakeStore;

#[tokio::test]
async fn con_61_1_a_forgotten_person_ends_with_the_step_forgotten() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let on = read_person(&store, &person_sequence()).await.unwrap();
    change_person(
        &ports.writer(&store),
        &person_sequence(),
        &on,
        &first_record(),
    )
    .await
    .unwrap();
    let gone = forget_person(&ports.writer(&store), &person_sequence())
        .await
        .unwrap();
    let last = gone.last().unwrap();
    assert_eq!(last.number().get(), 2);
    assert_eq!(end_reason_of(last).unwrap(), Some(EndReason::Forgotten));
    let again = forget_person(&ports.writer(&store), &person_sequence())
        .await
        .unwrap_err();
    assert_eq!(again.code_text(), "CYX_PERSON_NOT_FOUND");
    assert_eq!(store.names().len(), 2);
}

#[tokio::test]
async fn con_61_3_a_forgotten_person_is_read_without_a_record_and_a_change_writes_nothing() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let on = read_person(&store, &person_sequence()).await.unwrap();
    let held = change_person(
        &ports.writer(&store),
        &person_sequence(),
        &on,
        &first_record(),
    )
    .await
    .unwrap();
    forget_person(&ports.writer(&store), &person_sequence())
        .await
        .unwrap();
    let read = read_person(&store, &person_sequence()).await.unwrap();
    assert!(read.is_gone());
    assert_eq!(read.record(), None);
    let failure = change_person(
        &ports.writer(&store),
        &person_sequence(),
        &read,
        &first_record(),
    )
    .await
    .unwrap_err();
    assert_eq!(failure.code_text(), "CYX_PERSON_NOT_FOUND");
    let late = change_person(
        &ports.writer(&store),
        &person_sequence(),
        &held,
        &first_record(),
    )
    .await
    .unwrap_err();
    assert_eq!(late.code_text(), "CYX_PERSON_NOT_FOUND");
    assert_eq!(store.names().len(), 2);
}

#[tokio::test]
async fn con_61_1_every_failure_of_the_store_while_a_person_is_forgotten_is_answered() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let on = read_person(&store, &person_sequence()).await.unwrap();
    change_person(
        &ports.writer(&store),
        &person_sequence(),
        &on,
        &first_record(),
    )
    .await
    .unwrap();
    let forget = async |cut: &dyn crate::store::ObjectStore| {
        forget_person(&ports.writer(cut), &person_sequence()).await
    };
    assert!(crate::removal::tests::ports::every_cut(&store, forget).await > 2);
}
