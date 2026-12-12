//! The check of a whole store (STO-11.1, STO-11.13), cases 1 to 6 and 11 of the issue.

use super::memory_store::ListOrder;
use super::{
    Ports, alter, checked, content, content_object, listed, new_store, step_object, write_draft,
};

/// The draft with a gap of the tests.
const GAPPED: &str = "drafts/d_gap";

/// The draft without its snapshot of the tests.
const UNNAMED: &str = "drafts/d_lost";

#[tokio::test]
async fn sto_11_13_steps_after_a_gap_are_dropped() {
    let store = new_store();
    let ports = Ports::new(1);
    write_draft(&store, &ports, GAPPED, 5, &[]).await;
    store.remove(&step_object(GAPPED, 3));
    let report = checked(&store).await;
    let (damaged, dropped) = listed(&report);
    assert!(damaged.is_empty());
    assert_eq!(
        dropped,
        vec![step_object(GAPPED, 4), step_object(GAPPED, 5)]
    );
}

#[tokio::test]
async fn sto_11_13_a_step_naming_an_absent_snapshot_and_all_after_it_are_dropped() {
    let store = new_store();
    let ports = Ports::new(1);
    let first = content(&store, "first version").await;
    let lost = content(&store, "version before 2").await;
    write_draft(&store, &ports, UNNAMED, 4, &[(1, first), (2, lost)]).await;
    store.remove(&content_object(&lost));
    let (damaged, dropped) = listed(&checked(&store).await);
    assert!(damaged.is_empty());
    assert_eq!(
        dropped,
        vec![
            step_object(UNNAMED, 2),
            step_object(UNNAMED, 3),
            step_object(UNNAMED, 4),
        ]
    );
}

#[tokio::test]
async fn sto_11_13_a_content_with_one_byte_changed_is_damaged() {
    let store = new_store();
    let name = content(&store, "a dashboard").await;
    alter(&store, &content_object(&name), 0);
    let (damaged, dropped) = listed(&checked(&store).await);
    assert_eq!(damaged, vec![content_object(&name)]);
    assert!(dropped.is_empty());
}

#[tokio::test]
async fn sto_11_13_a_step_whose_checksum_fails_and_the_next_are_dropped() {
    let store = new_store();
    let ports = Ports::new(1);
    write_draft(&store, &ports, GAPPED, 3, &[]).await;
    let second = step_object(GAPPED, 2);
    let bytes = store.bytes(&second);
    let at = bytes
        .windows(4)
        .position(|window| window == b"\"at\"")
        .unwrap();
    alter(&store, &second, at + 20);
    let (damaged, dropped) = listed(&checked(&store).await);
    assert!(damaged.is_empty());
    assert_eq!(dropped, vec![second, step_object(GAPPED, 3)]);
}

#[tokio::test]
async fn sto_11_13_proof_and_other_names_are_not_read_nor_listed() {
    let store = new_store();
    store.put("proof/0193-check", b"not a step".to_vec());
    store.put("content/notes", b"not content".to_vec());
    store.put("readme", b"not a step".to_vec());
    store.put("drafts/d_7k2m/1/1", b"not a step".to_vec());
    let report = checked(&store).await;
    assert!(report.is_clean());
    let (damaged, dropped) = listed(&report);
    assert!(damaged.is_empty() && dropped.is_empty());
}

#[tokio::test]
async fn sto_11_1_the_check_writes_nothing() {
    let store = new_store();
    let ports = Ports::new(1);
    let first = content(&store, "first version").await;
    write_draft(&store, &ports, GAPPED, 5, &[(1, first)]).await;
    store.remove(&step_object(GAPPED, 3));
    alter(&store, &content_object(&first), 2);
    store.take_writes();
    let before = store.names();
    let report = checked(&store).await;
    assert!(!report.is_clean());
    assert_eq!(store.take_writes(), (0, Vec::new()));
    assert_eq!(store.names(), before);
}

#[tokio::test]
async fn sto_11_13_the_same_store_listed_in_reverse_gives_the_same_report() {
    let store = new_store();
    let ports = Ports::new(1);
    let first = content(&store, "first version").await;
    let lost = content(&store, "version before 2").await;
    let damaged = content(&store, "a damaged one").await;
    write_draft(&store, &ports, GAPPED, 5, &[]).await;
    write_draft(&store, &ports, UNNAMED, 4, &[(1, first), (2, lost)]).await;
    store.remove(&step_object(GAPPED, 3));
    store.remove(&content_object(&lost));
    alter(&store, &content_object(&damaged), 1);
    let sorted = listed(&checked(&store).await);
    store.list_in(ListOrder::Reversed);
    let reversed = listed(&checked(&store).await);
    assert_eq!(sorted, reversed);
    assert_eq!(sorted.0, vec![content_object(&damaged)]);
    let mut dropped = sorted.1.clone();
    dropped.sort();
    assert_eq!(dropped, sorted.1);
    assert_eq!(dropped.len(), 5);
}
