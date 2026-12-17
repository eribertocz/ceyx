//! A session another server changed meanwhile (SGN-4.1, SGN-4.5, SGN-4.8, SGN-4.10, STO-3.3):
//! its first step taken at its creation, a step of its use or of its end taken first, a session
//! signed in without `sid`, and a void one.

use std::time::Duration;

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::SessionsSessionDevice;
use ceyx_index::session::{session_end_body, whole_milliseconds};
use ceyx_storage::sequence::{NewStep, StepHolding, StepNumber, StepPlace};
use ceyx_storage::session::{HeldSessions, SealedRead, SessionIdentifier};

use super::{
    Setup, TOKEN_WITHOUT_SID, after_now, cookie_of, new_session, new_session_of, with_cookie,
};
use crate::session::CreatedSession;

/// Writes `step` after the last step of `created`, then lets another server create it first:
/// the next write of that number finds it taken. Answers the name of its object.
async fn taken_next(setup: &Setup, created: &CreatedSession, step: NewStep) -> String {
    let steps = setup.sessions().steps;
    let sequence = created.session.sequence().unwrap();
    let SealedRead::Found(last) = steps.end(&sequence, None).await.unwrap() else {
        panic!("the session has a step");
    };
    let before = setup.store.objects();
    steps
        .write(&sequence, Some(&last), step)
        .await
        .unwrap()
        .unwrap();
    let mut written: Vec<String> = setup.store.objects().into_keys().collect();
    written.retain(|name| !before.contains_key(name));
    let name = written.remove(0);
    let bytes = setup.store.take(&name);
    setup.store.taken_first(&name, bytes);
    name
}

/// The step that ends a session.
fn end_step() -> NewStep {
    NewStep {
        holding: StepHolding::State(session_end_body()),
        record_id: None,
        claim: None,
    }
}

#[tokio::test]
async fn sgn_4_8_sto_3_3_a_use_whose_step_another_server_took_answers_that_step() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let created = setup.create(&mut feed, &mut HeldSessions::new()).await;
    setup.clock.advance(Duration::from_mins(10));
    taken_next(&setup, &created, created.session.record().step().unwrap()).await;
    let cookie = cookie_of(&created);
    let used = setup
        .sessions()
        .of_request(
            &mut feed,
            &mut HeldSessions::new(),
            &with_cookie(&cookie, "act"),
        )
        .await
        .unwrap();
    assert_eq!(used.record().last_used, whole_milliseconds(after_now(0)));
}

#[tokio::test]
async fn sgn_4_5_a_use_whose_step_another_server_ended_or_that_does_not_open_is_refused() {
    for taken in ["ended", "does not open"] {
        let setup = Setup::new(1);
        let mut feed = setup.feed_on(&setup.store).await;
        let created = setup.create(&mut feed, &mut HeldSessions::new()).await;
        setup.clock.advance(Duration::from_mins(10));
        let name = taken_next(&setup, &created, end_step()).await;
        if taken == "does not open" {
            setup
                .store
                .taken_first(&name, b"not a sealed step".to_vec());
        }
        let cookie = cookie_of(&created);
        let refused = setup
            .sessions()
            .of_request(
                &mut feed,
                &mut HeldSessions::new(),
                &with_cookie(&cookie, "act"),
            )
            .await;
        assert_eq!(
            refused.unwrap_err(),
            Failure::new(ErrorCode::SIGN_SESSION_ENDED),
            "{taken}"
        );
    }
}

#[tokio::test]
async fn sgn_4_10_an_end_after_a_live_step_another_server_took_ends_the_session() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    taken_next(&setup, &created, created.session.record().step().unwrap()).await;
    let sessions = setup.sessions();
    sessions
        .end(&mut feed, &mut memory, &created.session)
        .await
        .unwrap();
    let refused = sessions
        .of_request(
            &mut feed,
            &mut HeldSessions::new(),
            &with_cookie(&cookie_of(&created), "act"),
        )
        .await;
    assert_eq!(
        refused.unwrap_err(),
        Failure::new(ErrorCode::SIGN_SESSION_ENDED)
    );
}

#[tokio::test]
async fn sgn_4_1_a_first_step_another_server_took_or_that_does_not_open_fails_the_creation() {
    for opens in [true, false] {
        // Another server with the same randomness a moment later: the same identifier, another
        // write.
        let rehearsal = Setup::new(1);
        rehearsal.clock.advance(Duration::from_millis(1));
        let mut feed = rehearsal.feed_on(&rehearsal.store).await;
        rehearsal.create(&mut feed, &mut HeldSessions::new()).await;
        let (name, bytes) = rehearsal
            .store
            .objects()
            .into_iter()
            .find(|(name, _)| name.starts_with("sessions/"))
            .unwrap();
        let setup = Setup::new(1);
        let taken = if opens {
            bytes
        } else {
            b"not a sealed step".to_vec()
        };
        setup.store.taken_first(&name, taken);
        let mut feed = setup.feed_on(&setup.store).await;
        let failed = setup
            .sessions()
            .create(
                &mut feed,
                &mut HeldSessions::new(),
                new_session(SessionsSessionDevice::Phone),
            )
            .await;
        assert_eq!(failed.unwrap_err(), Failure::internal(), "{opens}");
    }
}

#[tokio::test]
async fn sgn_4_2_a_session_signed_in_without_sid_keeps_none() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let created = setup
        .sessions()
        .create(
            &mut feed,
            &mut HeldSessions::new(),
            new_session_of(SessionsSessionDevice::Phone, TOKEN_WITHOUT_SID),
        )
        .await
        .unwrap();
    assert_eq!(created.session.record().entry.sid, None);
}

#[tokio::test]
async fn sgn_4_5_a_session_whose_step_is_void_is_refused_as_required() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let sequence = SessionIdentifier::from_bytes([0xab; 32])
        .sequence()
        .unwrap();
    let void = NewStep {
        holding: StepHolding::Void(StepPlace {
            sequence: sequence.clone(),
            number: StepNumber::FIRST,
        }),
        record_id: None,
        claim: None,
    };
    let steps = setup.sessions().steps;
    steps.write(&sequence, None, void).await.unwrap().unwrap();
    let refused = setup
        .sessions()
        .of_request(
            &mut feed,
            &mut HeldSessions::new(),
            &with_cookie(&"ab".repeat(32), "auto"),
        )
        .await;
    assert_eq!(refused.unwrap_err(), Failure::new(ErrorCode::SIGN_REQUIRED));
}

#[tokio::test]
async fn con_44_3_sgn_4_10_a_session_ended_by_name_after_a_step_another_server_took() {
    for (taken, ended) in [("live", true), ("ended", false), ("does not open", false)] {
        let setup = Setup::new(1);
        let mut feed = setup.feed_on(&setup.store).await;
        let mut memory = HeldSessions::new();
        let created = setup.create(&mut feed, &mut memory).await;
        let step = if taken == "live" {
            created.session.record().step().unwrap()
        } else {
            end_step()
        };
        let name = taken_next(&setup, &created, step).await;
        if taken == "does not open" {
            setup
                .store
                .taken_first(&name, b"not a sealed step".to_vec());
        }
        let sequence = created.session.sequence().unwrap();
        let answer = setup
            .sessions()
            .end_named(&mut feed, &mut memory, &sequence)
            .await;
        assert_eq!(answer, Ok(ended), "{taken}");
        assert_eq!(setup.index.entry(&sequence).unwrap(), None, "{taken}");
    }
}
