//! Writing a step and how its "create" is decided (STO-3.3, STO-3.4, STO-3.7, STO-3.8,
//! STO-3.9, STO-3.10, STO-3.11, CON-37.2, CON-37.4, CON-37.6).

use ceyx_clock_and_randomness::new_identifier;
use ceyx_contracts::document::Node;
use ceyx_contracts::generated::{StepKind, Uuid};

use super::fake_store::{FakeStore, ScriptedCreate};
use super::{
    Ports, TestFolder, body, code, number, randomness, sequence, state, void, write_steps, written,
};
use crate::sequence::{
    NewStep, StepHolding, StepRead, WriteOutcome, end_of, read_content, read_step, state_of,
    write_content,
};
use crate::store::ReadOutcome;

/// A step holding `label` as one change (STO-3.10).
fn change(label: &str) -> NewStep {
    NewStep {
        holding: StepHolding::Change(body(vec![("label", Node::Text(label.to_owned()))])),
        record_id: None,
        claim: None,
    }
}

#[tokio::test]
async fn con_37_6_a_step_over_5_000_000_bytes_is_internal_and_nothing_is_sent() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let large = body(vec![("text", Node::Text("a".repeat(5_000_000)))]);
    let step = NewStep {
        holding: StepHolding::State(large),
        record_id: None,
        claim: None,
    };
    let failure = ports
        .writer(&store)
        .write(&sequence("items/a"), None, step)
        .await
        .unwrap_err();
    assert_eq!(code(&failure), "CYX_INTERNAL");
    assert!(store.take_sent().is_empty());
}

#[tokio::test]
async fn con_37_2_a_body_with_a_field_of_its_own_is_written_and_read_as_given() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let given = body(vec![("unknown_to_the_step", Node::Boolean(true))]);
    let step = NewStep {
        holding: StepHolding::State(given.clone()),
        record_id: None,
        claim: None,
    };
    let items = sequence("items/a");
    written(
        ports
            .writer(&store)
            .write(&items, None, step)
            .await
            .unwrap(),
    );
    let StepRead::Found(read) = read_step(&store, &items, number(1)).await.unwrap() else {
        panic!("absent");
    };
    assert_eq!(read.document().body.as_ref(), Some(&given));
}

#[tokio::test]
async fn sto_3_3_of_two_writers_of_step_4_one_writes_and_the_other_finds_it_taken() {
    let folder = TestFolder::new(3);
    let store = folder.store();
    let (first, second) = (Ports::new(1), Ports::new(2));
    let items = sequence("items/a");
    let steps = vec![state("1"), state("2"), state("3")];
    let third = write_steps(&store, &first, &items, None, steps)
        .await
        .unwrap();
    let first_writer = first.writer(&store);
    let second_writer = second.writer(&store);
    let (one, two) = tokio::join!(
        first_writer.write(&items, Some(&third), state("4 first")),
        second_writer.write(&items, Some(&third), state("4 second")),
    );
    match (one.unwrap(), two.unwrap()) {
        (WriteOutcome::Written(mine), WriteOutcome::Taken(theirs))
        | (WriteOutcome::Taken(theirs), WriteOutcome::Written(mine)) => {
            assert_eq!(mine, theirs);
            assert_eq!(mine.number(), number(4));
        }
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn sto_3_8_con_37_4_a_create_that_succeeds_and_answers_unclear_is_written_after_one_send() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    store.script(&[ScriptedCreate::WriteThenUnclear]);
    let outcome = ports
        .writer(&store)
        .write(&sequence("items/a"), None, state("1"))
        .await;
    assert_eq!(written(outcome.unwrap()).number(), number(1));
    assert_eq!(store.take_sent().len(), 1);
}

#[tokio::test]
async fn sto_3_8_con_37_4_an_unclear_create_read_absent_is_sent_again_with_the_same_bytes() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    store.script(&[ScriptedCreate::UnclearWithoutWrite]);
    let outcome = ports
        .writer(&store)
        .write(&sequence("items/a"), None, state("1"))
        .await;
    written(outcome.unwrap());
    let sent = store.take_sent();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0], sent[1]);
}

#[tokio::test]
async fn sto_3_8_three_unclear_creates_each_read_absent_are_unavailable_after_three_sends() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    store.script(&[ScriptedCreate::UnclearWithoutWrite; 3]);
    let outcome = ports
        .writer(&store)
        .write(&sequence("items/a"), None, state("1"))
        .await;
    assert_eq!(code(&outcome.unwrap_err()), "CYX_STO_UNAVAILABLE");
    let sent = store.take_sent();
    assert_eq!(sent.len(), 3);
    assert!(sent.iter().all(|bytes| *bytes == sent[0]));
    assert!(store.names().is_empty());
}

#[tokio::test]
async fn sto_3_8_an_unclear_create_whose_read_finds_another_write_id_is_taken() {
    let store = FakeStore::default();
    let (mine, theirs) = (Ports::new(1), Ports::new(2));
    let items = sequence("items/a");
    let other = write_steps(&store, &theirs, &items, None, vec![state("theirs")]).await;
    store.script(&[ScriptedCreate::UnclearWithoutWrite]);
    let outcome = mine.writer(&store).write(&items, None, state("mine")).await;
    assert_eq!(outcome.unwrap(), WriteOutcome::Taken(other.unwrap()));
}

#[tokio::test]
async fn sto_3_8_exists_with_the_writers_own_write_id_is_written() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    store.script(&[ScriptedCreate::WriteThenExists]);
    let outcome = ports
        .writer(&store)
        .write(&sequence("items/a"), None, state("1"))
        .await;
    written(outcome.unwrap());
    assert_eq!(store.take_sent().len(), 1);
}

#[tokio::test]
async fn sto_3_11_a_void_step_wins_and_the_late_step_of_its_own_writer_is_taken() {
    let store = FakeStore::default();
    let (owner, settler) = (Ports::new(1), Ports::new(2));
    let items = sequence("items/b");
    let steps = (1..=6).map(|index| state(&index.to_string())).collect();
    let sixth = write_steps(&store, &owner, &items, None, steps)
        .await
        .unwrap();
    let StepRead::Found(read_sixth) = read_step(&store, &items, number(6)).await.unwrap() else {
        panic!("absent");
    };
    let settled = settler
        .writer(&store)
        .write(&items, Some(&read_sixth), void("items/b", 7))
        .await;
    let void_step = written(settled.unwrap());
    assert!(void_step.is_void());
    let late = owner
        .writer(&store)
        .write(&items, Some(&sixth), state("7"))
        .await;
    assert_eq!(late.unwrap(), WriteOutcome::Taken(void_step));
}

#[tokio::test]
async fn sto_3_9_a_step_is_written_only_after_a_step_of_its_own_sequence() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let first = write_steps(&store, &ports, &sequence("items/a"), None, vec![state("1")]).await;
    let outcome = ports
        .writer(&store)
        .write(&sequence("items/c"), first.as_ref(), state("2"))
        .await;
    assert_eq!(code(&outcome.unwrap_err()), "CYX_INTERNAL");
    assert_eq!(store.take_sent().len(), 1);
}

#[tokio::test]
async fn sto_3_4_content_written_first_and_the_step_that_names_it_both_read_back() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let content = write_content(&store, b"{\"tiles\":[]}".to_vec(), 0)
        .await
        .unwrap();
    let named = content.object_name().unwrap().as_str().to_owned();
    let step = NewStep {
        holding: StepHolding::State(body(vec![("content", Node::Text(named))])),
        record_id: None,
        claim: None,
    };
    let items = sequence("items/a");
    let mine = written(
        ports
            .writer(&store)
            .write(&items, None, step)
            .await
            .unwrap(),
    );
    let read = read_content(&store, &content, 64).await.unwrap();
    assert_eq!(read, ReadOutcome::Found(b"{\"tiles\":[]}".to_vec()));
    let StepRead::Found(step) = read_step(&store, &items, number(1)).await.unwrap() else {
        panic!("absent");
    };
    assert_eq!(step, mine);
}

#[tokio::test]
async fn sto_3_7_two_acts_with_the_same_body_have_different_write_ids_from_the_ports() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let one = write_steps(
        &store,
        &ports,
        &sequence("items/a"),
        None,
        vec![state("same")],
    )
    .await;
    let two = write_steps(
        &store,
        &ports,
        &sequence("items/b"),
        None,
        vec![state("same")],
    )
    .await;
    let (one, two) = (one.unwrap(), two.unwrap());
    assert_ne!(one.document().write_id, two.document().write_id);
    assert_eq!(one.document().body, two.document().body);
    let replica = randomness(1);
    for step in [one, two] {
        let expected = new_identifier(&ports.clock, &replica).unwrap();
        let expected = Uuid::parse(&expected.hyphenated().to_string()).unwrap();
        assert_eq!(step.document().write_id, expected);
    }
}

#[tokio::test]
async fn sto_3_10_the_caller_chooses_a_state_or_a_change() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let edits = sequence("drafts/a");
    let steps = vec![change("first edit"), state("whole")];
    let last = write_steps(&store, &ports, &edits, None, steps)
        .await
        .unwrap();
    assert_eq!(last.document().kind, StepKind::State);
    let StepRead::Found(first) = read_step(&store, &edits, number(1)).await.unwrap() else {
        panic!("absent");
    };
    assert_eq!(first.document().kind, StepKind::Change);
}

#[tokio::test]
async fn sto_3_10_a_change_written_is_read_with_its_kind_and_body_and_is_the_state() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let edits = sequence("drafts/b");
    let step = change("one edit");
    let StepHolding::Change(given) = step.holding.clone() else {
        panic!("not a change");
    };
    let mine = written(
        ports
            .writer(&store)
            .write(&edits, None, step)
            .await
            .unwrap(),
    );
    let StepRead::Found(read) = read_step(&store, &edits, number(1)).await.unwrap() else {
        panic!("absent");
    };
    assert_eq!(read.document().kind, StepKind::Change);
    assert_eq!(read.document().body.as_ref(), Some(&given));
    let end = end_of(&store, &edits).await.unwrap();
    assert_eq!(state_of(&store, end).await.unwrap(), Some(mine));
}
