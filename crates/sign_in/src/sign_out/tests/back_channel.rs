//! The back-channel sign-out ends the sessions of a `sid` or of a person on every server, once
//! per (`iss`, `jti`) within 10 minutes (SGN-7.2, CON-45.7, CON-45.8).

use std::time::Duration;

use ceyx_clock_and_randomness::Clock;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_server::{Reply, ReplyBody, Status};
use ceyx_storage::session::HeldSessions;

use super::super::{BackChannelOutcome, SEEN_FOR, SeenLogoutTokens, back_channel_reply};
use super::tokens::{OF_PERSON, OTHER_AUDIENCE, OTHER_SID, VALID};
use super::{Setup, secret, sign_out_request};

#[tokio::test]
async fn sgn_7_2_a_logout_token_for_a_sid_ends_its_sessions_on_every_server() {
    let setup = Setup::new();
    let mut feed = setup.feed().await;
    let mut memory = HeldSessions::new();
    let first = setup.create(&mut feed, &mut memory).await;
    let second = setup.create(&mut feed, &mut memory).await;
    let outcome = setup
        .back_channel()
        .sign_out(&mut feed, &mut memory, &secret(VALID))
        .await;
    assert!(matches!(
        outcome,
        Ok(BackChannelOutcome::Ended {
            sessions: 2,
            person: Some(_)
        })
    ));
    let sessions = setup.sessions();
    for created in [&first, &second] {
        assert_eq!(
            setup
                .index
                .entry(&created.session.sequence().unwrap())
                .unwrap(),
            None
        );
        let head = sign_out_request(created);
        for server in [&mut memory, &mut HeldSessions::new()] {
            let refused = sessions
                .of_request(&mut feed, server, &head)
                .await
                .unwrap_err();
            assert_eq!(refused.code_text(), ErrorCode::SIGN_SESSION_ENDED.as_str());
        }
    }
}

#[tokio::test]
async fn sgn_7_2_a_logout_token_without_sid_ends_the_sessions_of_the_person() {
    let setup = Setup::new();
    let mut feed = setup.feed().await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let outcome = setup
        .back_channel()
        .sign_out(&mut feed, &mut memory, &secret(OF_PERSON))
        .await;
    assert!(matches!(
        outcome,
        Ok(BackChannelOutcome::Ended {
            sessions: 1,
            person: Some(_)
        })
    ));
    let head = sign_out_request(&created);
    let refused = setup
        .sessions()
        .of_request(&mut feed, &mut HeldSessions::new(), &head)
        .await
        .unwrap_err();
    assert_eq!(refused.code_text(), ErrorCode::SIGN_SESSION_ENDED.as_str());
}

#[tokio::test]
async fn con_45_7_a_token_with_no_session_or_a_refused_token_ends_nothing() {
    let setup = Setup::new();
    let mut feed = setup.feed().await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let names = setup.store.names();
    let back_channel = setup.back_channel();
    let none = back_channel
        .sign_out(&mut feed, &mut memory, &secret(OTHER_SID))
        .await;
    assert_eq!(
        none,
        Ok(BackChannelOutcome::Ended {
            sessions: 0,
            person: None
        })
    );
    let refused = back_channel
        .sign_out(&mut feed, &mut memory, &secret(OTHER_AUDIENCE))
        .await;
    assert_eq!(refused, Err(Failure::new(ErrorCode::SIGN_TOKEN_INVALID)));
    assert_eq!(setup.store.names(), names);
    let head = sign_out_request(&created);
    assert!(
        setup
            .sessions()
            .of_request(&mut feed, &mut HeldSessions::new(), &head)
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn con_45_7_con_45_8_the_same_jti_again_answers_200_and_ends_nothing() {
    let setup = Setup::new();
    let mut feed = setup.feed().await;
    let mut memory = HeldSessions::new();
    setup.create(&mut feed, &mut memory).await;
    let back_channel = setup.back_channel();
    back_channel
        .sign_out(&mut feed, &mut memory, &secret(VALID))
        .await
        .unwrap();
    let created = setup.create(&mut feed, &mut memory).await;
    let again = back_channel
        .sign_out(&mut feed, &mut memory, &secret(VALID))
        .await;
    assert_eq!(again, Ok(BackChannelOutcome::AlreadySeen));
    assert!(
        setup
            .index
            .entry(&created.session.sequence().unwrap())
            .unwrap()
            .is_some()
    );
    assert_eq!(
        back_channel_reply(&again),
        Reply::new(Status::Ok, ReplyBody::Empty)
    );
}

#[tokio::test]
async fn con_45_8_a_jti_is_kept_by_iss_and_jti_for_10_minutes() {
    let setup = Setup::new();
    let seen = SeenLogoutTokens::new();
    let start = setup.clock.monotonic();
    assert!(seen.first_sight("issuer-a", "jti-1", start).unwrap());
    assert!(!seen.first_sight("issuer-a", "jti-1", start).unwrap());
    assert!(seen.first_sight("issuer-b", "jti-1", start).unwrap());
    setup
        .clock
        .advance(SEEN_FOR.checked_sub(Duration::from_millis(1)).unwrap());
    assert!(
        !seen
            .first_sight("issuer-a", "jti-1", setup.clock.monotonic())
            .unwrap()
    );
    setup.clock.advance(Duration::from_millis(1));
    assert!(
        seen.first_sight("issuer-a", "jti-1", setup.clock.monotonic())
            .unwrap()
    );
    assert_eq!(SEEN_FOR, Duration::from_mins(10));
}

#[test]
fn con_45_7_the_answers_of_the_back_channel() {
    assert_eq!(
        back_channel_reply(&Ok(BackChannelOutcome::Ended {
            sessions: 0,
            person: None
        })),
        Reply::new(Status::Ok, ReplyBody::Empty)
    );
    let invalid = Failure::new(ErrorCode::SIGN_TOKEN_INVALID);
    assert_eq!(
        back_channel_reply(&Err(invalid)),
        Reply::back_channel_failure(invalid)
    );
    assert_ne!(
        Reply::back_channel_failure(invalid),
        Reply::failure(invalid)
    );
}
