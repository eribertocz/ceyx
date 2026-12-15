//! The index of sessions across servers: creation and end travel in the feed (SGN-4.10).

use ceyx_storage::session::{SessionIdentifier, write_session_step};

use super::super::{SessionIndex, SessionPerson, session_end_body};
use super::{Setup, entry, follower, session, step_name};
use ceyx_storage::sequence::{NewStep, StepHolding};

/// The state step that ends a session.
fn end_step() -> NewStep {
    NewStep {
        holding: StepHolding::State(session_end_body()),
        record_id: None,
        claim: None,
    }
}

#[tokio::test]
async fn sgn_4_10_a_session_created_on_one_server_is_indexed_on_another() {
    let setup = Setup::new();
    let mut feed = setup.feed().await;
    setup.create(&mut feed, 7, true).await;
    let view = setup.view();
    let mut follower = follower(&setup, &view);
    let index = SessionIndex::new();
    follower.round(&index).await.unwrap();
    index.read_named(&setup.follower_steps()).await.unwrap();
    assert_eq!(index.entry(&session(7)).unwrap(), Some(entry(7)));
    let person = SessionPerson::new(entry(7).person.issuer().to_owned(), "person-1".to_owned());
    assert_eq!(index.of_person(&person).unwrap(), vec![session(7)]);
    assert_eq!(
        index.of_sid("provider-session-7").unwrap(),
        vec![session(7)]
    );
    assert_eq!(index.of_sid("provider-session-8").unwrap(), vec![]);
}

#[tokio::test]
async fn sgn_4_10_the_sealed_announcement_is_settled_through_the_seal() {
    let setup = Setup::new();
    let mut feed = setup.feed().await;
    setup.create(&mut feed, 7, false).await;
    let view = setup.view();
    let mut follower = follower(&setup, &view);
    let index = SessionIndex::new();
    follower.round(&index).await.unwrap();
    assert!(!follower.is_unsettled(&session(7)));
    index.read_named(&setup.follower_steps()).await.unwrap();
    assert_eq!(index.entry(&session(7)).unwrap(), Some(entry(7)));
}

#[tokio::test]
async fn sgn_4_10_an_announcement_never_done_is_settled_by_a_sealed_void_step() {
    let setup = Setup::new();
    let mut feed = setup.feed().await;
    let sequence = session(9);
    super::write(
        &mut feed,
        ceyx_storage::feed::FeedRecord::Announcement {
            sequence: sequence.clone(),
            number: ceyx_storage::sequence::StepNumber::FIRST,
        },
    )
    .await;
    let view = setup.view();
    let mut follower = follower(&setup, &view);
    let index = SessionIndex::new();
    follower.round(&index).await.unwrap();
    assert!(follower.is_unsettled(&sequence));
    setup.clock.advance(std::time::Duration::from_secs(31));
    follower.round(&index).await.unwrap();
    assert!(!follower.is_unsettled(&sequence));
    let read = setup
        .follower_steps()
        .read(&sequence, ceyx_storage::sequence::StepNumber::FIRST)
        .await
        .unwrap();
    let ceyx_storage::session::SealedRead::Found(step) = read else {
        panic!("the void step opens: {read:?}");
    };
    assert!(step.is_void());
    index.read_named(&setup.follower_steps()).await.unwrap();
    assert_eq!(index.entry(&sequence).unwrap(), None);
}

#[tokio::test]
async fn sgn_4_10_a_session_ended_on_one_server_leaves_the_index_of_another() {
    let setup = Setup::new();
    let mut feed = setup.feed().await;
    let first = setup.create(&mut feed, 7, true).await;
    setup.create(&mut feed, 8, true).await;
    let view = setup.view();
    let mut follower = follower(&setup, &view);
    let index = SessionIndex::new();
    follower.round(&index).await.unwrap();
    index.read_named(&setup.follower_steps()).await.unwrap();
    let identifier = SessionIdentifier::from_bytes([7; 32]);
    let steps = setup.writer_steps();
    let written = write_session_step(&steps, &mut feed, &identifier, Some(&first), end_step())
        .await
        .unwrap();
    assert!(written.notice.is_some());
    follower.round(&index).await.unwrap();
    index.read_named(&setup.follower_steps()).await.unwrap();
    assert_eq!(index.entry(&session(7)).unwrap(), None);
    assert_eq!(index.entry(&session(8)).unwrap(), Some(entry(8)));
}

#[tokio::test]
async fn sgn_4_10_an_end_read_before_the_creation_keeps_the_session_ended() {
    let setup = Setup::new();
    let mut feed = setup.feed().await;
    let first = setup.create(&mut feed, 7, false).await;
    let identifier = SessionIdentifier::from_bytes([7; 32]);
    let steps = setup.writer_steps();
    write_session_step(&steps, &mut feed, &identifier, Some(&first), end_step())
        .await
        .unwrap();
    let index = SessionIndex::new();
    let view = setup.view();
    let mut follower = follower(&setup, &view);
    follower.round(&index).await.unwrap();
    index.read_named(&setup.follower_steps()).await.unwrap();
    assert_eq!(index.entry(&session(7)).unwrap(), None);
}

#[tokio::test]
async fn sgn_4_2_a_session_step_that_does_not_open_leaves_the_index() {
    let setup = Setup::new();
    let mut feed = setup.feed().await;
    setup.create(&mut feed, 7, true).await;
    setup.create(&mut feed, 8, true).await;
    let copied = setup.store.object(&step_name(&session(8), 1)).unwrap();
    setup.store.put(&step_name(&session(7), 1), copied);
    let view = setup.view();
    let mut follower = follower(&setup, &view);
    let index = SessionIndex::new();
    index.created(session(7), entry(7)).unwrap();
    let _ = follower.round(&index).await;
    index.read_named(&setup.follower_steps()).await.unwrap();
    assert_eq!(index.entry(&session(7)).unwrap(), None);
    assert_eq!(index.entry(&session(8)).unwrap(), Some(entry(8)));
}
