//! Sessions from memory (STO-7.7; test case 39).

use super::{KEY, Ports, found, keys, session, session_sequence, write_steps};
use crate::feed::{FeedRecord, Notice};
use crate::sequence::tests::fake_store::FakeStore;
use crate::session::{HeldSessions, SealedRead};

/// The number of storage requests of `store` since the last call: reads and lists.
fn requests(store: &FakeStore) -> usize {
    store.take_reads().len() + store.take_lists()
}

#[tokio::test]
async fn sto_7_7_test_case_39_a_held_session_makes_no_storage_request() {
    let store = FakeStore::default();
    let keys = keys(&[KEY]);
    let ports = Ports::new(1);
    let steps = ports.steps(&store, &keys);
    write_steps(&steps, &session_sequence(), 2).await;
    requests(&store);
    let mut held = HeldSessions::new();
    assert!(found(&held.session(&steps, &session()).await.unwrap()));
    assert!(requests(&store) <= 3);
    for _ in 0..1_000 {
        assert!(found(&held.session(&steps, &session()).await.unwrap()));
    }
    assert_eq!(requests(&store), 0);
    assert_eq!(store.take_sent().len(), 2);
}

#[tokio::test]
async fn sto_7_7_a_held_session_is_read_again_after_a_notice_and_every_5_minutes() {
    let store = FakeStore::default();
    let keys = keys(&[KEY]);
    let ports = Ports::new(1);
    let steps = ports.steps(&store, &keys);
    let first = write_steps(&steps, &session_sequence(), 1).await;
    let mut held = HeldSessions::new();
    held.session(&steps, &session()).await.unwrap();
    let second = steps
        .write(&session_sequence(), Some(&first), super::state("later"))
        .await
        .unwrap();
    assert!(second.is_ok());
    requests(&store);
    held.note(&FeedRecord::Notice(Notice::SessionStep {
        sequence: session_sequence(),
        number: crate::sequence::StepNumber::new(2).unwrap(),
    }));
    let SealedRead::Found(step) = held.session(&steps, &session()).await.unwrap() else {
        panic!("absent");
    };
    assert_eq!(step.number().get(), 2);
    assert!(requests(&store) > 0);
    ports.wait(299);
    held.session(&steps, &session()).await.unwrap();
    assert_eq!(requests(&store), 0);
    ports.wait(1);
    held.session(&steps, &session()).await.unwrap();
    assert!(requests(&store) > 0);
    held.read_again(&session()).unwrap();
    held.session(&steps, &session()).await.unwrap();
    assert!(requests(&store) > 0);
}

#[tokio::test]
async fn sto_7_7_a_session_whose_step_does_not_open_is_no_longer_held() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    write_steps(&ports.steps(&store, &keys(&[KEY])), &session_sequence(), 1).await;
    let other = keys(&[super::SECOND_KEY]);
    let steps = ports.steps(&store, &other);
    let mut held = HeldSessions::new();
    assert_eq!(
        held.session(&steps, &session()).await.unwrap(),
        SealedRead::NotOpened
    );
    assert_eq!(
        held.session(&steps, &session()).await.unwrap(),
        SealedRead::NotOpened
    );
    let absent = crate::session::SessionIdentifier::from_bytes([3; 32]);
    assert_eq!(
        held.session(&steps, &absent).await.unwrap(),
        SealedRead::Absent
    );
}

#[tokio::test]
async fn adm_6_6_sto_7_7_a_use_kept_in_memory_outlives_the_reading_of_its_session() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let keys = keys(&[KEY]);
    let steps = ports.steps(&store, &keys);
    write_steps(&steps, &session_sequence(), 1).await;
    let mut held = HeldSessions::new();
    let used = ceyx_clock_and_randomness::Clock::wall_time(&ports.clock);
    held.keep_use(&session(), used).unwrap();
    assert_eq!(held.kept_use(&session()).unwrap(), None, "not held yet");
    held.session(&steps, &session()).await.unwrap();
    held.keep_use(&session(), used).unwrap();
    held.read_again(&session()).unwrap();
    held.session(&steps, &session()).await.unwrap();
    assert_eq!(held.kept_use(&session()).unwrap(), Some(used));
    held.forget(&session()).unwrap();
    assert_eq!(held.kept_use(&session()).unwrap(), None);
}

#[tokio::test]
async fn sto_5_17_while_a_feed_cannot_be_followed_every_request_reads_the_session_again() {
    let store = FakeStore::default();
    let keys = keys(&[KEY]);
    let ports = Ports::new(1);
    let steps = ports.steps(&store, &keys);
    let first = write_steps(&steps, &session_sequence(), 1).await;
    let mut held = HeldSessions::new();
    held.session(&steps, &session()).await.unwrap();
    held.read_every_time(true);
    for _ in 0..3 {
        requests(&store);
        assert!(found(&held.session(&steps, &session()).await.unwrap()));
        assert_eq!(requests(&store), 1);
    }
    // A step no notice told of, as the one of a sign-out on another server.
    let second = steps
        .write(&session_sequence(), Some(&first), super::state("ended"))
        .await
        .unwrap();
    assert!(second.is_ok());
    let SealedRead::Found(step) = held.session(&steps, &session()).await.unwrap() else {
        panic!("absent");
    };
    assert_eq!(step.number().get(), 2);
    held.read_every_time(false);
    requests(&store);
    held.session(&steps, &session()).await.unwrap();
    assert_eq!(requests(&store), 0);
}
