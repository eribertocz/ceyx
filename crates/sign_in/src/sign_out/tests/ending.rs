//! Ending a session named by the index (SGN-7.2, SGN-4.10): one already ended, one whose step
//! another server took, and a failure of storage while a back-channel sign-out ends sessions.

use ceyx_contracts::error::ErrorClass;
use ceyx_storage::session::{HeldSessions, SealedRead};

use super::super::BackChannelOutcome;
use super::super::ending::end_named;
use super::store::MemoryStore;
use super::tokens::VALID;
use super::{Setup, secret, sign_out_request};
use crate::session::CreatedSession;

/// The name of the object a second step of the session of `created` is written at, after
/// writing it: the session is then live at its second step.
async fn second_step(setup: &Setup, created: &CreatedSession) -> String {
    let sessions = setup.sessions();
    let sequence = created.session.sequence().unwrap();
    let SealedRead::Found(first) = sessions.steps.end(&sequence, None).await.unwrap() else {
        panic!("the session has its first step");
    };
    let before = setup.store.names();
    let step = created.session.record().step().unwrap();
    sessions
        .steps
        .write(&sequence, Some(&first), step)
        .await
        .unwrap()
        .unwrap();
    let mut written = setup.store.names();
    written.retain(|name| !before.contains(name));
    assert_eq!(written.len(), 1);
    written.remove(0)
}

#[tokio::test]
async fn sgn_7_2_a_session_already_ended_is_not_ended_again() {
    let setup = Setup::new();
    let mut feed = setup.feed().await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let sessions = setup.sessions();
    sessions
        .sign_out(&mut feed, &mut memory, &sign_out_request(&created))
        .await
        .unwrap();
    let names = setup.store.names();
    let sequence = created.session.sequence().unwrap();
    let ended = end_named(&sessions, &mut feed, &mut memory, &sequence).await;
    assert_eq!(ended, Ok(false));
    assert_eq!(setup.store.names(), names);
}

#[tokio::test]
async fn sgn_7_2_a_step_another_server_took_is_read_and_the_session_ended_after_it() {
    let setup = Setup::new();
    let mut feed = setup.feed().await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let second = second_step(&setup, &created).await;
    let bytes = setup.store.take(&second);
    setup.store.taken_first(&second, bytes);
    let sequence = created.session.sequence().unwrap();
    let sessions = setup.sessions();
    let ended = end_named(&sessions, &mut feed, &mut memory, &sequence).await;
    assert_eq!(ended, Ok(true));
    let refused = sessions
        .of_request(
            &mut feed,
            &mut HeldSessions::new(),
            &sign_out_request(&created),
        )
        .await
        .unwrap_err();
    assert_eq!(refused.class(), ErrorClass::NotSignedIn);
}

#[tokio::test]
async fn sgn_7_2_a_step_another_server_took_that_does_not_open_ends_nothing() {
    let setup = Setup::new();
    let mut feed = setup.feed().await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let second = second_step(&setup, &created).await;
    setup.store.take(&second);
    setup
        .store
        .taken_first(&second, b"not a sealed step".to_vec());
    let sequence = created.session.sequence().unwrap();
    let ended = end_named(&setup.sessions(), &mut feed, &mut memory, &sequence).await;
    assert_eq!(ended, Ok(false));
    assert_eq!(setup.index.entry(&sequence).unwrap(), None);
}

#[tokio::test]
async fn sgn_7_2_a_failure_of_storage_is_answered_and_the_same_token_read_again() {
    let setup = Setup::new();
    let mut feed = setup.feed().await;
    let mut memory = HeldSessions::new();
    setup.create(&mut feed, &mut memory).await;
    let back_channel = setup.back_channel();
    setup.store.fail_reads(true);
    let failed = back_channel
        .sign_out(&mut feed, &mut memory, &secret(VALID))
        .await;
    assert_eq!(failed, Err(MemoryStore::failure()));
    setup.store.fail_reads(false);
    let again = back_channel
        .sign_out(&mut feed, &mut memory, &secret(VALID))
        .await;
    assert!(matches!(
        again,
        Ok(BackChannelOutcome::Ended {
            sessions: 1,
            person: Some(_)
        })
    ));
}
