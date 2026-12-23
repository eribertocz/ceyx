//! The renewals of one issuer entry among several: the groups with its prefix (REL-5.3), its own
//! sessions only (REL-5.6), and the provider asked with nothing of the server held (REL-5.1).

use ceyx_roles::Role;
use ceyx_storage::session::HeldSessions;

use super::tokens::{RENEWED, RENEWED_READER};
use super::{Installation, MemoryStore, SIGN_IN_REFRESH, ScriptedProvider, Server, token_answer};
use crate::attempt::{GroupsSource, ProviderMetadata};
use crate::renewal::{Renewal, RenewalSettings, RenewalStart};

#[tokio::test]
async fn rel_5_3_test_case_23_the_groups_of_a_renewal_have_the_prefix_of_the_entry() {
    let store = MemoryStore::default();
    let installation = Installation::new(GroupsSource::IdToken);
    let settings = RenewalSettings {
        group_prefix: "partner/",
        ..installation.settings()
    };
    let server = Server::new(1, None);
    let session = server.sign_in(&store, &installation).await;
    server.wait(240);
    let provider =
        ScriptedProvider::answering(vec![Ok(token_answer(Some(RENEWED), "access-1", None))]);
    let renewals = server.renewals(&store, &provider, &installation, &settings);
    let (mut feed, mut memory) = (server.feed(&store).await, HeldSessions::new());
    let renewal = renewals.renew(&mut feed, &mut memory, &session).await;
    assert_eq!(
        renewal,
        Ok(Renewal::Ended),
        "partner/bi-authors has no role"
    );
    assert_eq!(server.record(&store, &session).await, None);
}

#[tokio::test]
async fn rel_5_6_a_session_of_another_issuer_ends_and_its_refresh_token_is_never_sent() {
    let store = MemoryStore::default();
    let installation = Installation::new(GroupsSource::IdToken);
    let server = Server::new(1, None);
    let session = server.sign_in(&store, &installation).await;
    server.wait(240);
    let issuer = "https://partner.example.invalid";
    let document = format!(
        r#"{{"issuer":"{issuer}","authorization_endpoint":"{issuer}/authorize","token_endpoint":"{issuer}/token","jwks_uri":"{issuer}/keys"}}"#
    );
    let partner = Installation {
        provider: ProviderMetadata::read(document.as_bytes(), issuer, GroupsSource::IdToken)
            .unwrap(),
        ..Installation::new(GroupsSource::IdToken)
    };
    let settings = partner.settings();
    let provider = ScriptedProvider::answering(vec![Ok(token_answer(None, "access-1", None))]);
    let renewals = server.renewals(&store, &provider, &partner, &settings);
    let (mut feed, mut memory) = (server.feed(&store).await, HeldSessions::new());
    let renewal = renewals.renew(&mut feed, &mut memory, &session).await;
    assert_eq!(renewal, Ok(Renewal::Ended));
    assert!(provider.requests().is_empty());
    assert_eq!(server.record(&store, &session).await, None);
}

#[tokio::test]
async fn rel_5_1_the_provider_is_asked_with_neither_the_feed_nor_the_sessions_held() {
    let store = MemoryStore::default();
    let installation = Installation::new(GroupsSource::IdToken);
    let settings = installation.settings();
    let server = Server::new(1, None);
    let session = server.sign_in(&store, &installation).await;
    server.wait(240);
    let answer = token_answer(Some(RENEWED_READER), "access-1", None);
    let provider = ScriptedProvider::answering(vec![Ok(answer)]);
    let renewals = server.renewals(&store, &provider, &installation, &settings);
    let (mut feed, mut memory) = (server.feed(&store).await, HeldSessions::new());
    let start = renewals.start_renew(&mut feed, &mut memory, &session).await;
    let Ok(RenewalStart::Ask(claimed)) = start else {
        panic!("claimed");
    };
    assert_eq!(format!("{claimed:?}"), "ClaimedRenewal(..)");
    assert!(provider.requests().is_empty(), "claimed before it is asked");
    let asked = renewals.ask(*claimed).await.unwrap();
    assert_eq!(provider.bodies().len(), 1);
    assert!(provider.bodies()[0].contains(SIGN_IN_REFRESH));
    let kept = renewals.keep(&mut feed, &mut memory, &session, asked).await;
    let Ok(Renewal::Renewed(record)) = kept else {
        panic!("renewed");
    };
    assert_eq!(record.role, Role::Reader);
    assert_eq!(server.record(&store, &session).await, Some(record));
}
