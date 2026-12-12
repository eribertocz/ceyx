//! The principles of storage, shown on sequences: every object is written once (STO-1.2),
//! storage is the only truth (STO-1.3), nothing is half saved (STO-1.4), the "create" of a step
//! is the commit point (STO-1.7), and instants and identifiers come from the ports (STO-1.8).

use std::time::Duration;

use ceyx_contracts::document::Node;

use super::fake_store::{FakeStore, ScriptedCreate};
use super::{Ports, TestFolder, body, code, number, sequence, state, write_steps, written};
use crate::sequence::{
    NewStep, StepHolding, StepRead, WriteOutcome, end_of, read_content, read_step, state_of,
    write_content,
};
use crate::store::{ObjectStore, ReadOutcome};

/// The bytes of step `step` of `items/a` in `store`, which must be found.
async fn step_bytes(store: &dyn ObjectStore, step: u64) -> Vec<u8> {
    let object = sequence("items/a").step_object(number(step)).unwrap();
    match ObjectStore::read(store, &object, 5_000_000).await.unwrap() {
        ReadOutcome::Found(bytes) => bytes,
        ReadOutcome::Absent => panic!("absent"),
    }
}

/// The bytes `{"tiles":[]}` of a content.
const TILES: &[u8] = b"{\"tiles\":[]}";

#[tokio::test]
async fn sto_1_2_a_step_written_is_never_rewritten_by_a_second_write_of_its_number() {
    let store = FakeStore::default();
    let (first, second) = (Ports::new(1), Ports::new(2));
    let items = sequence("items/a");
    let mine = written(
        first
            .writer(&store)
            .write(&items, None, state("first"))
            .await
            .unwrap(),
    );
    let kept = step_bytes(&store, 1).await;
    let outcome = second
        .writer(&store)
        .write(&items, None, state("second"))
        .await
        .unwrap();
    assert_eq!(outcome, WriteOutcome::Taken(mine));
    assert_eq!(step_bytes(&store, 1).await, kept);
    assert_eq!(store.names().len(), 1);
}

#[tokio::test]
async fn sto_1_2_sto_1_3_a_second_store_on_the_same_folder_reads_the_same_steps_and_state() {
    let folder = TestFolder::new(6);
    let store = folder.store();
    let ports = Ports::new(1);
    let items = sequence("items/a");
    let one = write_steps(&store, &ports, &items, None, vec![state("1")]).await;
    let kept = step_bytes(&store, 1).await;
    let two = write_steps(&store, &ports, &items, one.clone(), vec![state("2")]).await;
    let three = write_steps(&store, &ports, &items, two.clone(), vec![state("3")]).await;
    assert_eq!(step_bytes(&store, 1).await, kept);
    let second = folder.store();
    let end = end_of(&second, &items).await.unwrap();
    assert_eq!(end, three);
    assert_eq!(state_of(&second, end).await.unwrap(), three);
    for (step, expected) in (1..=3).zip([one, two, three]) {
        let read = read_step(&second, &items, number(step)).await;
        assert_eq!(read.unwrap(), StepRead::Found(expected.unwrap()));
    }
}

#[tokio::test]
async fn sto_1_4_a_write_that_fails_leaves_no_step_a_reader_can_meet() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let items = sequence("items/a");
    store.script(&[ScriptedCreate::UnclearWithoutWrite; 3]);
    let outcome = ports.writer(&store).write(&items, None, state("1")).await;
    assert_eq!(code(&outcome.unwrap_err()), "CYX_STO_UNAVAILABLE");
    assert_eq!(
        read_step(&store, &items, number(1)).await.unwrap(),
        StepRead::Absent
    );
    assert_eq!(end_of(&store, &items).await.unwrap(), None);
    assert!(store.names().is_empty());
}

#[tokio::test]
async fn sto_1_7_content_written_without_its_step_is_not_an_act_done() {
    let store = FakeStore::default();
    let content = write_content(&store, TILES.to_vec(), 0).await.unwrap();
    let read = read_content(&store, &content, 64).await.unwrap();
    assert_eq!(read, ReadOutcome::Found(TILES.to_vec()));
    assert_eq!(end_of(&store, &sequence("items/a")).await.unwrap(), None);
}

#[tokio::test]
async fn sto_1_7_once_the_step_naming_the_content_is_created_the_act_is_found() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let items = sequence("items/a");
    let content = write_content(&store, TILES.to_vec(), 0).await.unwrap();
    assert_eq!(end_of(&store, &items).await.unwrap(), None);
    let named = Node::Text(content.object_name().unwrap().as_str().to_owned());
    let holding = StepHolding::State(body(vec![("content", named)]));
    let StepHolding::State(given) = holding.clone() else {
        panic!("not a state");
    };
    let step = NewStep {
        holding,
        record_id: None,
        claim: None,
    };
    let outcome = ports.writer(&store).write(&items, None, step).await;
    let mine = written(outcome.unwrap());
    let end = end_of(&store, &items).await.unwrap().unwrap();
    assert_eq!(end, mine);
    assert_eq!(end.document().body.as_ref(), Some(&given));
    let read = read_content(&store, &content, 64).await.unwrap();
    assert_eq!(read, ReadOutcome::Found(TILES.to_vec()));
}

#[tokio::test]
async fn sto_1_8_the_same_ports_give_the_same_instants_and_the_same_bytes() {
    let stores = [FakeStore::default(), FakeStore::default()];
    let items = sequence("items/a");
    let mut bytes = Vec::new();
    for store in &stores {
        let ports = Ports::new(1);
        let one = write_steps(store, &ports, &items, None, vec![state("1")]).await;
        ports.clock.advance(Duration::from_millis(1_500));
        let two = write_steps(store, &ports, &items, one.clone(), vec![state("2")]).await;
        let (one, two) = (one.unwrap(), two.unwrap());
        assert_eq!(one.document().at.as_str(), "2026-12-10T09:00:12.500Z");
        assert_eq!(two.document().at.as_str(), "2026-12-10T09:00:14.000Z");
        bytes.push((step_bytes(store, 1).await, step_bytes(store, 2).await));
    }
    assert_eq!(bytes[0], bytes[1]);
}
