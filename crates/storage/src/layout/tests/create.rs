//! Creating the first step of the layout sequence (STO-11.15, STO-3.3).

use std::sync::Mutex;

use ceyx_contracts::generated::StepKind;

use super::{
    PlantingStore, Ports, YieldingStore, body_of, code_of, integer, layout_body, layout_sequence,
    store_with, write_layout_step,
};
use crate::layout::{KnownLayout, LayoutRead, ensure_layout, read_layout_sequence};
use crate::sequence::tests::fake_store::FakeStore;
use crate::sequence::{Step, StepHolding, StepNumber, StepRead, read_step};

/// The step 1 of the layout sequence of `store`, which must exist.
async fn first_step(store: &FakeStore) -> Step {
    match read_step(store, &layout_sequence(), StepNumber::FIRST)
        .await
        .unwrap()
    {
        StepRead::Found(step) => step,
        StepRead::Absent => panic!("no step 1"),
    }
}

/// The object name of step 1 of the layout sequence.
fn first_object() -> String {
    layout_sequence()
        .step_object(StepNumber::FIRST)
        .unwrap()
        .as_str()
        .to_owned()
}

/// On an empty store, step 1 is written: kind `state`, body `ceyx.layout` 1.0.0 with layout 1,
/// no record and no claim.
#[tokio::test]
async fn sto_11_15_on_an_empty_store_step_1_with_layout_1_is_created() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    assert_eq!(
        ensure_layout(&ports.writer(&store)).await.unwrap(),
        KnownLayout::One
    );
    assert_eq!(store.names(), vec![first_object()]);
    let step = first_step(&store).await;
    let document = step.document();
    assert_eq!(document.kind, StepKind::State);
    assert_eq!(document.record_id, None);
    assert_eq!(document.claim, None);
    let body = document.body.as_ref().unwrap();
    assert_eq!(body, &layout_body(1));
    assert_eq!(
        read_layout_sequence(&store).await.unwrap(),
        LayoutRead::Known(KnownLayout::One)
    );
}

/// Storage test case 33: two creations at once on an empty store; one creates and the other
/// reads the step it created.
#[tokio::test]
async fn sto_11_15_two_creations_at_once_make_one_step() {
    let store = FakeStore::default();
    let yielding = YieldingStore(&store);
    let (first, second) = (Ports::new(1), Ports::new(2));
    let (first_writer, second_writer) = (first.writer(&yielding), second.writer(&yielding));
    let (one, two) = tokio::join!(ensure_layout(&first_writer), ensure_layout(&second_writer));
    assert_eq!(one.unwrap(), KnownLayout::One);
    assert_eq!(two.unwrap(), KnownLayout::One);
    assert_eq!(store.take_sent().len(), 2);
    assert_eq!(store.names(), vec![first_object()]);
    assert_eq!(
        first_step(&store).await.document().body.as_ref(),
        Some(&layout_body(1))
    );
}

/// With a step already, creating only reads it.
#[tokio::test]
async fn sto_11_15_with_a_step_creating_only_reads() {
    let store = store_with(layout_body(1)).await;
    let ports = Ports::new(1);
    assert_eq!(
        ensure_layout(&ports.writer(&store)).await.unwrap(),
        KnownLayout::One
    );
    assert!(store.take_sent().is_empty());
}

/// Creating on a store whose state step names layout 2 writes nothing.
#[tokio::test]
async fn sto_11_2_creating_on_layout_2_is_layout_newer_and_writes_nothing() {
    let store = store_with(layout_body(2)).await;
    let ports = Ports::new(1);
    let failure = ensure_layout(&ports.writer(&store)).await.unwrap_err();
    assert_eq!(code_of(&failure), "CYX_STO_LAYOUT_NEWER");
    assert!(store.take_sent().is_empty());
}

/// Creating on a store whose state step is of another contract writes nothing.
#[tokio::test]
async fn sto_11_15_creating_on_a_body_of_another_contract_is_corrupt() {
    let store = store_with(body_of("ceyx.entry", vec![("layout", integer(1))])).await;
    let ports = Ports::new(1);
    let failure = ensure_layout(&ports.writer(&store)).await.unwrap_err();
    assert_eq!(code_of(&failure), "CYX_STO_CORRUPT");
    assert!(store.take_sent().is_empty());
}

/// A step another server created between the read and the create is read as any step: layout
/// 2 there is a layout this version does not know.
#[tokio::test]
async fn sto_11_2_a_taken_step_naming_layout_2_is_layout_newer() {
    let elsewhere = FakeStore::default();
    write_layout_step(&elsewhere, None, StepHolding::State(layout_body(2))).await;
    let planted = elsewhere.take_sent().remove(0);
    let store = FakeStore::default();
    let planting = PlantingStore {
        store: &store,
        planted: Mutex::new(Some((first_object(), planted))),
    };
    let ports = Ports::new(1);
    let failure = ensure_layout(&ports.writer(&planting)).await.unwrap_err();
    assert_eq!(code_of(&failure), "CYX_STO_LAYOUT_NEWER");
    assert_eq!(store.take_sent().len(), 1);
}
