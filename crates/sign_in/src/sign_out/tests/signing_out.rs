//! Signing out ends the session of the cookie on every server (SGN-7.1, CON-45.6).

use ceyx_contracts::error::ErrorCode;
use ceyx_storage::session::HeldSessions;

use super::super::SignedOut;
use super::store::MemoryStore;
use super::{Setup, sign_out_request};

#[tokio::test]
async fn sgn_7_1_signing_out_ends_the_session_on_every_server() {
    let setup = Setup::new();
    let mut feed = setup.feed().await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let sequence = created.session.sequence().unwrap();
    let head = sign_out_request(&created);
    let sessions = setup.sessions();
    let signed_out = sessions.sign_out(&mut feed, &mut memory, &head).await;
    assert_eq!(
        signed_out.unwrap(),
        SignedOut::Ended {
            sid: Some("provider-session-1".to_owned()),
            person: created.session.record().entry.person.clone(),
        }
    );
    assert_eq!(setup.index.entry(&sequence).unwrap(), None);
    for server in [&mut memory, &mut HeldSessions::new()] {
        let refused = sessions
            .of_request(&mut feed, server, &head)
            .await
            .unwrap_err();
        assert_eq!(refused.code_text(), ErrorCode::SIGN_SESSION_ENDED.as_str());
    }
}

#[tokio::test]
async fn con_45_6_signing_out_an_ended_session_ends_nothing() {
    let setup = Setup::new();
    let mut feed = setup.feed().await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let head = sign_out_request(&created);
    let sessions = setup.sessions();
    sessions
        .sign_out(&mut feed, &mut memory, &head)
        .await
        .unwrap();
    let names = setup.store.names();
    let again = sessions.sign_out(&mut feed, &mut memory, &head).await;
    assert_eq!(again.unwrap(), SignedOut::NoSession);
    assert_eq!(setup.store.names(), names);
    let mut without_cookie = head.clone();
    without_cookie.headers.retain(|(name, _)| name != "Cookie");
    let none = sessions
        .sign_out(&mut feed, &mut HeldSessions::new(), &without_cookie)
        .await;
    assert_eq!(none.unwrap(), SignedOut::NoSession);
}

#[tokio::test]
async fn sgn_7_1_a_failure_of_storage_is_answered_unchanged() {
    let setup = Setup::new();
    let mut feed = setup.feed().await;
    let created = setup.create(&mut feed, &mut HeldSessions::new()).await;
    setup.store.fail_reads(true);
    let failed = setup
        .sessions()
        .sign_out(
            &mut feed,
            &mut HeldSessions::new(),
            &sign_out_request(&created),
        )
        .await;
    assert_eq!(failed, Err(MemoryStore::failure()));
}

#[test]
fn sgn_1_3_signing_out_shows_no_sid_when_printed() {
    let ended = SignedOut::Ended {
        sid: Some("provider-session-1".to_owned()),
        person: ceyx_index::session::SessionPerson::new(
            "https://id.example.test".to_owned(),
            "person-1".to_owned(),
        ),
    };
    assert_eq!(format!("{ended:?}"), "Ended(..)");
    assert_eq!(format!("{:?}", SignedOut::NoSession), "NoSession");
}
