//! When the access token is renewed, and when it may be sent (SGN-5.3).

use ceyx_storage::session::{HeldSessions, TokenGeneration};

use super::{Installation, ScriptedProvider, Server, after_sign_in};
use crate::accipiter_token::TokenAcceptance;
use crate::attempt::{GroupsSource, SecretText};
use crate::renewal::{RENEWAL_AHEAD, Renewal, access_token_sendable, renewal_due};
use crate::session::SessionTokens;

/// Tokens whose access token expires 300 seconds after the sign-in, or never said when
/// `expires` is false.
fn tokens(expires: bool) -> SessionTokens {
    SessionTokens {
        access_token: SecretText::new("access-0".to_owned()),
        refresh_token: None,
        access_expires: expires.then(|| after_sign_in(300)),
        generation: TokenGeneration::FIRST,
        acceptance: TokenAcceptance::Unknown,
    }
}

#[test]
fn sgn_5_3_the_access_token_is_renewed_60_seconds_before_it_expires() {
    assert_eq!(RENEWAL_AHEAD.as_secs(), 60);
    let tokens_never_said = tokens(false);
    let tokens = tokens(true);
    assert!(!renewal_due(&tokens, after_sign_in(239)));
    assert!(renewal_due(&tokens, after_sign_in(240)));
    assert!(renewal_due(&tokens, after_sign_in(400)));
    assert!(!renewal_due(&tokens_never_said, after_sign_in(400)));
    assert!(access_token_sendable(
        &tokens_never_said,
        after_sign_in(400)
    ));
}

#[test]
fn sgn_5_3_an_access_token_known_to_have_expired_is_never_sent() {
    let tokens = tokens(true);
    assert!(access_token_sendable(&tokens, after_sign_in(299)));
    assert!(!access_token_sendable(&tokens, after_sign_in(300)));
    assert!(!access_token_sendable(&tokens, after_sign_in(301)));
}

#[tokio::test]
async fn sgn_5_3_a_session_is_not_renewed_before_its_time() {
    let store = super::MemoryStore::default();
    let installation = Installation::new(GroupsSource::IdToken);
    let settings = installation.settings();
    let server = Server::new(1, None);
    let session = server.sign_in(&store, &installation).await;
    let provider = ScriptedProvider::default();
    let renewals = server.renewals(&store, &provider, &installation, &settings);
    let mut feed = server.feed(&store).await;
    server.wait(239);
    let renewal = renewals
        .renew(&mut feed, &mut HeldSessions::new(), &session)
        .await
        .unwrap();
    assert_eq!(renewal, Renewal::NotDue);
    assert!(provider.requests().is_empty());
    assert!(store.names("renewal_claims/").is_empty());
}

#[test]
fn err_3_4_a_token_accipiter_refused_after_it_took_it_is_due_at_once() {
    let mut refused = tokens(true);
    refused.acceptance = TokenAcceptance::RefusedInUse;
    assert!(renewal_due(&refused, after_sign_in(0)));
    refused.acceptance = TokenAcceptance::Refused;
    assert!(
        !renewal_due(&refused, after_sign_in(0)),
        "one renewal, not a loop"
    );
}
