//! Settling announcements: by their step, by "done" `abandoned`, or by a void step after 30
//! seconds (STO-5.8, STO-3.11, storage test cases 15 and 16).

use ceyx_contracts::generated::StepKind;

use super::{
    Handed, MemoryStore, Ports, RecordingSink, abandoned, announcement, item, settled, step_at,
    uuid, write,
};

/// Only the settled places handed.
fn settled_only(handed: Vec<Handed>) -> Vec<Handed> {
    handed
        .into_iter()
        .filter(|handed| matches!(handed, Handed::Settled(..)))
        .collect()
}

#[tokio::test]
async fn sto_5_8_an_announcement_whose_step_exists_is_settled_in_the_round_that_read_it() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let first = ports.item_step(&store, 1, None).await;
    ports.item_step(&store, 1, Some(&first)).await;
    let mut writer = ports.server(&store, 0).await;
    write(&mut writer, vec![announcement(2)]).await;
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    follower.round(&sink).await.unwrap();
    assert_eq!(settled_only(sink.take()), [settled(2)]);
    assert!(!follower.is_unsettled(&item()));
}

#[tokio::test]
async fn sto_5_8_an_announcement_stays_unsettled_until_a_round_finds_its_step() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let first = ports.item_step(&store, 1, None).await;
    let mut writer = ports.server(&store, 0).await;
    write(&mut writer, vec![announcement(2)]).await;
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    for _ in 0..5 {
        follower.round(&sink).await.unwrap();
        assert!(follower.is_unsettled(&item()));
        ports.advance(2);
    }
    ports.item_step(&store, 1, Some(&first)).await;
    assert!(follower.is_unsettled(&item()));
    follower.round(&sink).await.unwrap();
    assert!(!follower.is_unsettled(&item()));
    assert_eq!(settled_only(sink.take()), [settled(2)]);
}

/// An item with step 1, an announcement of step 2 never followed by it, and a follower that
/// went round every 2 seconds for 28 seconds.
async fn announced_and_waited<'a>(
    store: &'a MemoryStore,
    ports: &'a Ports,
    sink: &RecordingSink,
) -> crate::follow::Follower<'a> {
    ports.item_step(store, 1, None).await;
    let mut writer = ports.server(store, 0).await;
    write(&mut writer, vec![announcement(2)]).await;
    let mut follower = ports.follower(store);
    for _ in 0..15 {
        follower.round(sink).await.unwrap();
        assert!(follower.is_unsettled(&item()));
        ports.advance(2);
    }
    assert_eq!(settled_only(sink.take()), []);
    assert_eq!(step_at(store, &item(), 2).await, None);
    follower
}

#[tokio::test]
async fn sto_5_8_an_announcement_unsettled_for_30_seconds_is_settled_by_a_void_step() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let sink = RecordingSink::default();
    let mut follower = announced_and_waited(&store, &ports, &sink).await;
    follower.round(&sink).await.unwrap();
    let void = step_at(&store, &item(), 2).await.unwrap();
    let document = void.document();
    assert_eq!(document.kind, StepKind::Void);
    let settles = document.settles.as_ref().unwrap();
    assert_eq!(
        (settles.sequence.as_str(), settles.number.get()),
        (item().as_str(), 2)
    );
    assert_eq!(document.server, uuid(super::OWN));
    assert!(!follower.is_unsettled(&item()));
    assert_eq!(settled_only(sink.take()), [settled(2)]);
    ports.advance(2);
    follower.round(&sink).await.unwrap();
    assert_eq!(settled_only(sink.take()), []);
}

#[tokio::test]
async fn sto_5_8_a_void_step_taken_by_the_late_step_of_the_act_still_settles_it() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let sink = RecordingSink::default();
    let mut follower = announced_and_waited(&store, &ports, &sink).await;
    let first = step_at(&store, &item(), 1).await.unwrap();
    store.hold_next_create();
    let late = ports.item_step(&store, 1, Some(&first)).await;
    store.create_held_first();
    let names = store.names();
    follower.round(&sink).await.unwrap();
    assert_eq!(step_at(&store, &item(), 2).await, Some(late));
    assert_eq!(store.names().len(), names.len() + 1);
    assert_eq!(step_at(&store, &item(), 3).await, None);
    assert!(!follower.is_unsettled(&item()));
    assert_eq!(settled_only(sink.take()), [settled(2)]);
}

#[tokio::test]
async fn sto_5_8_an_announcement_followed_by_done_abandoned_is_settled_without_a_void_step() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    ports.item_step(&store, 1, None).await;
    let mut writer = ports.server(&store, 0).await;
    write(&mut writer, vec![announcement(2)]).await;
    write(&mut writer, vec![abandoned(2)]).await;
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    follower.round(&sink).await.unwrap();
    assert!(!follower.is_unsettled(&item()));
    assert_eq!(settled_only(sink.take()), [settled(2)]);
    ports.advance(32);
    follower.round(&sink).await.unwrap();
    assert_eq!(step_at(&store, &item(), 2).await, None);
    assert_eq!(settled_only(sink.take()), []);
}
