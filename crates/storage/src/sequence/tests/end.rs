//! The end and the state of a sequence (STO-3.2, STO-3.5, STO-3.6, STO-3.9).

use super::fake_store::FakeStore;
use super::{Ports, TestFolder, code, number, sequence, state, void, write_steps};
use crate::sequence::{
    NewStep, SequenceName, Step, StepRead, end_after, end_of, read_step, state_of,
};
use crate::store::{ObjectName, ObjectStore};

/// Writes `count` states in `name` with `ports` and answers the last.
async fn states(store: &dyn ObjectStore, ports: &Ports, name: &SequenceName, count: u64) -> Step {
    let steps: Vec<NewStep> = (1..=count).map(|index| state(&index.to_string())).collect();
    write_steps(store, ports, name, None, steps).await.unwrap()
}

/// The object names of steps `from` to `to` of `name`.
fn step_names(name: &SequenceName, from: u64, to: u64) -> Vec<String> {
    (from..=to)
        .map(|step| name.step_object(number(step)).unwrap().as_str().to_owned())
        .collect()
}

#[tokio::test]
async fn sto_3_5_objects_beside_the_steps_that_are_not_steps_are_ignored() {
    let folder = TestFolder::new(4);
    let store = folder.store();
    let ports = Ports::new(1);
    let items = sequence("items/a");
    states(&store, &ports, &items, 3).await;
    for text in [
        "items/a/000000000/1",
        "items/a/notes",
        "items/a/000000001/000000000002",
    ] {
        let name = ObjectName::new(text).unwrap();
        store.create(&name, b"not a step".to_vec()).await.unwrap();
    }
    let end = end_of(&store, &items).await.unwrap().unwrap();
    assert_eq!(end.number(), number(3));
}

#[tokio::test]
async fn sto_3_5_the_end_of_5_000_steps_costs_three_reads_known_and_a_list_and_two_unknown() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let items = sequence("items/a");
    let last = states(&store, &ports, &items, 5_000).await;
    let read = read_step(&store, &items, number(4_998)).await.unwrap();
    let StepRead::Found(known) = read else {
        panic!("absent");
    };
    store.take_reads();
    store.take_lists();
    assert_eq!(end_after(&store, known).await.unwrap(), last);
    assert_eq!(store.take_reads(), step_names(&items, 4_999, 5_001));
    assert_eq!(store.take_lists(), 0);
    assert_eq!(end_of(&store, &items).await.unwrap(), Some(last));
    assert_eq!(store.take_reads(), step_names(&items, 5_000, 5_001));
    assert_eq!(store.take_lists(), 1);
}

#[tokio::test]
async fn sto_3_6_a_list_in_reverse_order_or_missing_the_last_10_steps_gives_the_same_end() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let items = sequence("items/a");
    let last = states(&store, &ports, &items, 30).await;
    assert_eq!(end_of(&store, &items).await.unwrap(), Some(last.clone()));
    let mut late = step_names(&items, 1, 20);
    late.reverse();
    store.list_instead(late);
    assert_eq!(end_of(&store, &items).await.unwrap(), Some(last));
}

#[tokio::test]
async fn sto_3_5_a_listed_step_that_is_not_in_the_store_reads_forward_from_1() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let items = sequence("items/a");
    let last = states(&store, &ports, &items, 5).await;
    let mut listed = step_names(&items, 1, 5);
    listed.extend(step_names(&items, 9, 9));
    store.list_instead(listed);
    assert_eq!(end_of(&store, &items).await.unwrap(), Some(last));
}

#[tokio::test]
async fn sto_3_9_a_reader_never_reads_past_a_missing_step() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let items = sequence("items/a");
    let fourth = states(&store, &ports, &items, 4).await;
    assert_eq!(fourth.number(), number(4));
    let third = items.step_object(number(3)).unwrap();
    store.delete(&third).await.unwrap();
    let read = read_step(&store, &items, number(2)).await.unwrap();
    let StepRead::Found(second) = read else {
        panic!("absent");
    };
    store.take_reads();
    let end = end_after(&store, second.clone()).await.unwrap();
    assert_eq!(end, second);
    assert_eq!(store.take_reads(), step_names(&items, 3, 3));
}

#[tokio::test]
async fn sto_3_2_the_state_is_read_back_over_void_steps() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let all_void = sequence("items/v");
    let steps = (1..=3).map(|step| void("items/v", step)).collect();
    write_steps(&store, &ports, &all_void, None, steps).await;
    let end = end_of(&store, &all_void).await.unwrap();
    assert_eq!(state_of(&store, end).await.unwrap(), None);

    for name in ["items/s", "items/d"] {
        let items = sequence(name);
        let steps = vec![
            state("1"),
            state("2"),
            state("3"),
            state("4"),
            void(name, 5),
            void(name, 6),
        ];
        write_steps(&store, &ports, &items, None, steps).await;
    }
    let end = end_of(&store, &sequence("items/s")).await.unwrap();
    let found = state_of(&store, end).await.unwrap().unwrap();
    assert_eq!(found.number(), number(4));
    let deleted = sequence("items/d").step_object(number(5)).unwrap();
    store.delete(&deleted).await.unwrap();
    let end = end_of(&store, &sequence("items/d")).await.unwrap();
    assert_eq!(end.as_ref().map(Step::number), Some(number(6)));
    let failure = state_of(&store, end).await.unwrap_err();
    assert_eq!(code(&failure), "CYX_STO_CORRUPT");
    assert_eq!(state_of(&store, None).await.unwrap(), None);
}

#[tokio::test]
async fn sto_3_5_a_damaged_step_stops_the_search_with_corrupt() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let items = sequence("items/a");
    let second = states(&store, &ports, &items, 2).await;
    let third = items.step_object(number(3)).unwrap();
    store.put(third.as_str(), b"{}".to_vec());
    let failure = end_after(&store, second).await.unwrap_err();
    assert_eq!(code(&failure), "CYX_STO_CORRUPT");
    let failure = end_of(&store, &items).await.unwrap_err();
    assert_eq!(code(&failure), "CYX_STO_CORRUPT");
}
