//! Reading the layout sequence (STO-11.2, STO-11.15, CON-42.1).

use super::{body_of, code_of, integer, layout_body, store_with};
use crate::layout::{KnownLayout, LayoutRead, read_layout_sequence};
use crate::sequence::StepHolding;
use crate::sequence::tests::fake_store::FakeStore;

/// Storage test case 32: an empty store has no step, and reading writes nothing.
#[tokio::test]
async fn sto_11_15_an_empty_store_has_no_step_and_reading_writes_nothing() {
    let store = FakeStore::default();
    assert_eq!(
        read_layout_sequence(&store).await.unwrap(),
        LayoutRead::NoStep
    );
    assert!(store.take_sent().is_empty());
    assert!(store.names().is_empty());
}

/// Storage test case 32: a state step naming layout 1.
#[tokio::test]
async fn sto_11_15_a_state_step_naming_layout_1_is_layout_1() {
    let store = store_with(layout_body(1)).await;
    assert_eq!(
        read_layout_sequence(&store).await.unwrap(),
        LayoutRead::Known(KnownLayout::One)
    );
    assert!(store.take_sent().is_empty());
}

/// Storage test case 32: a state step naming layout 2 is a layout this version does not know.
#[tokio::test]
async fn sto_11_2_a_state_step_naming_layout_2_is_layout_newer() {
    let store = store_with(layout_body(2)).await;
    let failure = read_layout_sequence(&store).await.unwrap_err();
    assert_eq!(code_of(&failure), "CYX_STO_LAYOUT_NEWER");
    assert!(store.take_sent().is_empty());
}

/// `CYX_STO_LAYOUT_NEWER` stops a start: its wait is 60 seconds (STO-4.16).
#[tokio::test]
async fn sto_11_2_layout_newer_waits_60_seconds() {
    let store = store_with(layout_body(2)).await;
    let failure = read_layout_sequence(&store).await.unwrap_err();
    assert_eq!(
        failure
            .retry_after_seconds()
            .map(ceyx_contracts::error::RetryAfterSeconds::get),
        Some(60)
    );
}

/// Contracts storage test case 13: a body with `layout` 0.
#[tokio::test]
async fn con_42_1_a_body_with_layout_0_is_corrupt() {
    let store = store_with(layout_body(0)).await;
    let failure = read_layout_sequence(&store).await.unwrap_err();
    assert_eq!(code_of(&failure), "CYX_STO_CORRUPT");
}

/// Contracts storage test case 13: a body with `layout` 1 and an unknown field.
#[tokio::test]
async fn con_42_1_a_body_with_an_unknown_field_is_corrupt() {
    let body = body_of(
        "ceyx.layout",
        vec![("layout", integer(1)), ("rollback", integer(1))],
    );
    let store = store_with(body).await;
    let failure = read_layout_sequence(&store).await.unwrap_err();
    assert_eq!(code_of(&failure), "CYX_STO_CORRUPT");
}

/// A body without `layout` fails the contract.
#[tokio::test]
async fn con_42_1_a_body_without_layout_is_corrupt() {
    let store = store_with(body_of("ceyx.layout", vec![])).await;
    let failure = read_layout_sequence(&store).await.unwrap_err();
    assert_eq!(code_of(&failure), "CYX_STO_CORRUPT");
}

/// A state step whose body is of another contract.
#[tokio::test]
async fn sto_11_15_a_body_of_another_contract_is_corrupt() {
    let body = body_of("ceyx.entry", vec![("layout", integer(1))]);
    let store = store_with(body).await;
    let failure = read_layout_sequence(&store).await.unwrap_err();
    assert_eq!(code_of(&failure), "CYX_STO_CORRUPT");
}

/// A step of kind `change` in the layout sequence is not a step of kind `state`.
#[tokio::test]
async fn sto_11_15_a_change_step_is_corrupt() {
    let store = FakeStore::default();
    super::write_layout_step(&store, None, StepHolding::Change(layout_body(1))).await;
    let failure = read_layout_sequence(&store).await.unwrap_err();
    assert_eq!(code_of(&failure), "CYX_STO_CORRUPT");
}

/// The state is the last step: layout 1 then a step naming layout 2.
#[tokio::test]
async fn sto_11_2_the_last_state_step_decides() {
    let store = FakeStore::default();
    let first = super::write_layout_step(&store, None, StepHolding::State(layout_body(1))).await;
    super::write_layout_step(&store, Some(&first), StepHolding::State(layout_body(2))).await;
    let failure = read_layout_sequence(&store).await.unwrap_err();
    assert_eq!(code_of(&failure), "CYX_STO_LAYOUT_NEWER");
}
