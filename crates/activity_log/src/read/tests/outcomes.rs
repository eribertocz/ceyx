//! The step that decides the outcome of a record that names the version it was made on
//! (CON-15.4).

use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::generated::ActivityRecordActedOnKind;
use ceyx_storage::sequence::{SequenceName, StepHolding, StepNumber, StepPlace};
use ceyx_storage::store::ObjectStore;

use super::{ENTRY, rename};
use crate::chain::tests::{MemoryStore, Ports, identity_of_bytes_for_tests};
use crate::day::tests::{body_holding, id_of, named_step, next_step};
use crate::read::{Delivered, delivered};
use crate::record::tests::{recorder, records};
use crate::record::{ActedOn, Recorder};

/// The entry of the tests as a sequence.
fn entry() -> String {
    format!("entries/{ENTRY}")
}

/// Records with `recorder` an act made on the state `on`, and answers its `record_id`.
async fn attempted_on(recorder: &Recorder<'_>, on: &str) -> String {
    let mut act = rename(1);
    act.object = Some(ActedOn::Item {
        kind: ActivityRecordActedOnKind::Dashboard,
        id: ENTRY.to_owned(),
        version: Some(identity_of_bytes_for_tests(&canonical_bytes(
            &body_holding(on).as_read,
        ))),
    });
    recorder.attempted(&act).await.unwrap().as_str().to_owned()
}

/// The outcome delivered of the record `record_id`.
async fn outcome_of(store: &MemoryStore, record_id: &str) -> Delivered {
    let written = records(store).await;
    let record = written
        .iter()
        .find(|record| id_of(record) == record_id)
        .unwrap();
    delivered(store, record).await.unwrap()
}

/// An act made on the state `on` whose step leaves the state `to`, and its `record_id`.
async fn done(
    store: &MemoryStore,
    (ports, recorder): (&Ports, &Recorder<'_>),
    (on, to): (&str, &str),
) -> String {
    let record_id = attempted_on(recorder, on).await;
    named_step(store, ports, &entry(), to, &record_id).await;
    record_id
}

#[tokio::test]
async fn con_15_4_with_a_version_only_the_step_after_it_decides() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    let server = (&ports, &recorder);
    let first = done(&store, server, ("nothing", "a")).await;
    let second = done(&store, server, ("a", "b")).await;
    let late = done(&store, server, ("a", "c")).await;
    assert_eq!(outcome_of(&store, &first).await, Delivered::NotDone);
    assert_eq!(outcome_of(&store, &second).await, Delivered::Done);
    assert_eq!(outcome_of(&store, &late).await, Delivered::NotDone);
}

#[tokio::test]
async fn con_15_4_the_step_after_each_return_of_the_version_decides() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    let server = (&ports, &recorder);
    done(&store, server, ("nothing", "view")).await;
    let mut acts = Vec::new();
    for (on, to) in [
        ("view", "edit"),
        ("edit", "view"),
        ("view", "edit"),
        ("edit", "edit"),
        ("edit", "view"),
    ] {
        acts.push(done(&store, server, (on, to)).await);
    }
    for act in &acts {
        assert_eq!(outcome_of(&store, act).await, Delivered::Done);
    }
}

#[tokio::test]
async fn con_15_4_void_steps_after_the_version_are_passed_over() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    let server = (&ports, &recorder);
    done(&store, server, ("nothing", "a")).await;
    let lost = attempted_on(&recorder, "a").await;
    for number in [2, 3] {
        let settled = StepHolding::Void(StepPlace {
            sequence: SequenceName::new(&entry()).unwrap(),
            number: StepNumber::new(number).unwrap(),
        });
        next_step(&store, &ports, &entry(), settled, None).await;
    }
    let act = done(&store, server, ("a", "b")).await;
    let late = done(&store, server, ("a", "c")).await;
    assert_eq!(outcome_of(&store, &lost).await, Delivered::NotDone);
    assert_eq!(outcome_of(&store, &act).await, Delivered::Done);
    assert_eq!(outcome_of(&store, &late).await, Delivered::NotDone);
}

#[tokio::test]
async fn con_15_4_sto_2_1_an_act_whose_version_was_removed_as_an_old_step_is_done() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    let server = (&ports, &recorder);
    done(&store, server, ("nothing", "a")).await;
    let act = done(&store, server, ("a", "b")).await;
    let first = SequenceName::new(&entry())
        .unwrap()
        .step_object(StepNumber::FIRST)
        .unwrap();
    store.delete(&first).await.unwrap();
    assert_eq!(outcome_of(&store, &act).await, Delivered::Done);
}
