//! The end of a session travels in the feed, and every server refuses it (SGN-4.5, SGN-4.10).

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::Uuid;
use ceyx_index::follow::Follower;
use ceyx_index::session::{SealedView, SessionIndex};
use ceyx_storage::session::HeldSessions;
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use super::super::Sessions;
use super::{Setup, cookie_of, issuers, limits, randomness, with_cookie};

#[tokio::test]
async fn sgn_4_5_an_ended_session_is_refused_with_session_ended() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let sessions = setup.sessions();
    let sequence = created.session.sequence().unwrap();
    sessions
        .end(&mut feed, &mut memory, &created.session)
        .await
        .unwrap();
    assert_eq!(setup.index.entry(&sequence).unwrap(), None);
    let head = with_cookie(&cookie_of(&created), "act");
    for server in [&mut memory, &mut HeldSessions::new()] {
        let refused = sessions
            .of_request(&mut feed, server, &head)
            .await
            .unwrap_err();
        assert_eq!(refused.code_text(), ErrorCode::SIGN_SESSION_ENDED.as_str());
    }
}

#[tokio::test]
async fn sgn_4_10_another_server_reads_a_held_session_again_on_its_feed_step() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let head = with_cookie(&cookie_of(&created), "auto");
    let other_index = SessionIndex::new();
    let other_randomness = randomness(9);
    let other = Sessions {
        steps: setup.steps_on(&setup.store, &setup.keys),
        index: &other_index,
        limits: limits(),
        issuers: issuers(),
    };
    let view = SealedView::new(&setup.store, &setup.keys, &other_randomness);
    let identity = Uuid::parse("01938f2a-0000-7000-8000-0000000000bb").unwrap();
    let mut follower = Follower::new(&view, &setup.clock, &other_randomness, identity);
    let mut other_held = HeldSessions::new();
    follower.round(&other_index).await.unwrap();
    other_index.read_named(&other.steps).await.unwrap();
    assert!(
        other_index
            .entry(&created.session.sequence().unwrap())
            .unwrap()
            .is_some()
    );
    other
        .of_request(&mut feed, &mut other_held, &head)
        .await
        .unwrap();
    setup
        .sessions()
        .end(&mut feed, &mut memory, &created.session)
        .await
        .unwrap();
    follower.round(&other_index).await.unwrap();
    other_index.tell(&mut other_held).unwrap();
    other_index.read_named(&other.steps).await.unwrap();
    assert_eq!(
        other_index
            .entry(&created.session.sequence().unwrap())
            .unwrap(),
        None
    );
    let refused = other
        .of_request(&mut feed, &mut other_held, &head)
        .await
        .unwrap_err();
    assert_eq!(refused.code_text(), ErrorCode::SIGN_SESSION_ENDED.as_str());
}

#[tokio::test]
async fn con_44_3_a_session_known_by_the_name_of_its_sequence_is_ended_on_every_server() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let sessions = setup.sessions();
    let sequence = created.session.sequence().unwrap();
    let head = with_cookie(&cookie_of(&created), "act");
    sessions
        .of_request(&mut feed, &mut memory, &head)
        .await
        .unwrap();
    assert!(
        sessions
            .end_named(&mut feed, &mut memory, &sequence)
            .await
            .unwrap()
    );
    assert_eq!(setup.index.entry(&sequence).unwrap(), None);
    for server in [&mut memory, &mut HeldSessions::new()] {
        let refused = sessions
            .of_request(&mut feed, server, &head)
            .await
            .unwrap_err();
        assert_eq!(refused.code_text(), ErrorCode::SIGN_SESSION_ENDED.as_str());
    }
    assert!(
        !sessions
            .end_named(&mut feed, &mut memory, &sequence)
            .await
            .unwrap()
    );
}

/// A store that fails every request.
struct FailingStore;

impl ObjectStore for FailingStore {
    fn create<'a>(&'a self, _: &'a ObjectName, _: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async { Err(Failure::internal()) })
    }

    fn read<'a>(&'a self, _: &'a ObjectName, _: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async { Err(Failure::internal()) })
    }

    fn list<'a>(&'a self, _: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async { Err(Failure::internal()) })
    }

    fn delete<'a>(&'a self, _: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async { Err(Failure::internal()) })
    }
}

#[tokio::test]
async fn con_44_3_a_session_ended_by_name_answers_the_failure_of_storage_unchanged() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let sequence = created.session.sequence().unwrap();
    let failing = FailingStore;
    let answer = setup
        .sessions_on(&failing)
        .end_named(&mut feed, &mut memory, &sequence)
        .await;
    assert_eq!(answer, Err(Failure::internal()));
}
