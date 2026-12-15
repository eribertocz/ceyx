//! Renewal refused or failed (SGN-5.5): the refresh grant, proved by the client (SGN-1.1).

use std::time::Duration;

use ceyx_http_client::{Method, OutboundFailure};
use ceyx_storage::session::{HeldSessions, SessionIdentifier};

use super::tokens::RENEWED;
use super::{
    Installation, MemoryStore, SIGN_IN_REFRESH, Scripted, ScriptedProvider, Server, token_answer,
};
use crate::attempt::GroupsSource;
use crate::renewal::{HeldClaim, Renewal};

/// A server, its store and a session signed in on it, 240 seconds later.
async fn signed_in() -> (Server, MemoryStore, Installation, SessionIdentifier) {
    let store = MemoryStore::default();
    let installation = Installation::new(GroupsSource::IdToken);
    let server = Server::new(1, None);
    let session = server.sign_in(&store, &installation).await;
    server.wait(240);
    (server, store, installation, session)
}

/// The claim of an answer [`Renewal::Unreachable`] whose pause is at least `seconds` and less
/// than half again.
fn held(renewal: Renewal, seconds: u64) -> HeldClaim {
    let Renewal::Unreachable(held) = renewal else {
        panic!("the provider could not be reached: {renewal:?}");
    };
    let base = Duration::from_secs(seconds);
    assert!(held.pause() >= base && held.pause() < base + base / 2);
    held
}

#[tokio::test]
async fn sgn_5_5_test_case_10_the_session_goes_on_and_renewal_is_tried_after_1_2_4_seconds() {
    let (server, store, installation, session) = signed_in().await;
    let answers: Vec<Scripted> = vec![
        Err(OutboundFailure::TimedOut),
        Ok((503, String::new())),
        Err(OutboundFailure::Unreachable),
        Ok(token_answer(Some(RENEWED), "access-1", Some("refresh-1"))),
    ];
    let provider = ScriptedProvider::answering(answers);
    let settings = installation.settings();
    let renewals = server.renewals(&store, &provider, &installation, &settings);
    let (mut feed, mut memory) = (server.feed(&store).await, HeldSessions::new());
    let mut renewal = renewals
        .renew(&mut feed, &mut memory, &session)
        .await
        .unwrap();
    for seconds in [1, 2, 4] {
        let claim = held(renewal, seconds);
        let record = server.record(&store, &session).await.unwrap();
        assert_eq!(record.tokens.access_token.expose(), "access-0");
        server.clock.advance(claim.pause());
        renewal = renewals
            .retry(&mut feed, &mut memory, &session, claim)
            .await
            .unwrap();
    }
    let Renewal::Renewed(record) = renewal else {
        panic!("renewed");
    };
    assert_eq!(record.tokens.access_token.expose(), "access-1");
    assert_eq!(server.record(&store, &session).await, Some(record));
    let expected = format!("grant_type=refresh_token&refresh_token={SIGN_IN_REFRESH}");
    assert_eq!(provider.bodies(), vec![expected; 4]);
    for request in provider.requests() {
        assert_eq!(request.method, Method::Post);
        assert_eq!(
            request.address,
            "https://login.example.invalid/tenant/token"
        );
        let proof = request
            .headers
            .iter()
            .find(|(name, _)| name == "Authorization");
        assert!(proof.is_some_and(|(_, value)| value.starts_with(b"Basic ")));
    }
}

#[tokio::test]
async fn sgn_5_5_the_session_ends_when_its_access_token_expires_before_the_provider_answers() {
    let (server, store, installation, session) = signed_in().await;
    let provider = ScriptedProvider::default();
    let settings = installation.settings();
    let renewals = server.renewals(&store, &provider, &installation, &settings);
    let (mut feed, mut memory) = (server.feed(&store).await, HeldSessions::new());
    let mut renewal = renewals
        .renew(&mut feed, &mut memory, &session)
        .await
        .unwrap();
    while let Renewal::Unreachable(claim) = renewal {
        assert!(server.record(&store, &session).await.is_some());
        server.clock.advance(claim.pause());
        renewal = renewals
            .retry(&mut feed, &mut memory, &session, claim)
            .await
            .unwrap();
    }
    assert_eq!(renewal, Renewal::Ended);
    assert_eq!(server.record(&store, &session).await, None);
    assert!(provider.requests().len() > 3);
}

#[tokio::test]
async fn sgn_5_5_the_session_ends_when_the_provider_refuses() {
    let refusals: [Scripted; 3] = [
        Ok((400, r#"{"error":"invalid_grant"}"#.to_owned())),
        Ok((401, r#"{"error":"invalid_client"}"#.to_owned())),
        Ok((
            200,
            r#"{"access_token":"access-1","token_type":"MAC"}"#.to_owned(),
        )),
    ];
    for refusal in refusals {
        let (server, store, installation, session) = signed_in().await;
        let provider = ScriptedProvider::answering(vec![refusal]);
        let settings = installation.settings();
        let renewals = server.renewals(&store, &provider, &installation, &settings);
        let (mut feed, mut memory) = (server.feed(&store).await, HeldSessions::new());
        let renewal = renewals
            .renew(&mut feed, &mut memory, &session)
            .await
            .unwrap();
        assert_eq!(renewal, Renewal::Ended);
        assert_eq!(server.record(&store, &session).await, None);
        assert_eq!(provider.requests().len(), 1);
    }
}
