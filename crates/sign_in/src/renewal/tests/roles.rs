//! The role and groups rewritten at renewal (SGN-6.2, ROL-1.7), and a person who leaves their
//! groups (ROL-8.2, SGN-4.3).

use ceyx_roles::Role;
use ceyx_storage::session::{HeldSessions, TokenGeneration};

use super::tokens::{RENEWED, RENEWED_NO_GROUP, RENEWED_READER, RENEWED_WITHOUT_GROUPS};
use super::{
    Installation, MemoryStore, SIGN_IN_REFRESH, ScriptedProvider, Server, after_sign_in,
    token_answer,
};
use crate::attempt::{GroupsSource, SecretText};
use crate::renewal::Renewal;
use crate::session::SessionRecord;

/// The renewal, 240 seconds after the sign-in, whose ID token is `id_token` and refresh token
/// `refresh`, and the session kept after it, `None` when it ended.
async fn renewal(id_token: &str, refresh: Option<&str>) -> (Renewal, Option<SessionRecord>) {
    let store = MemoryStore::default();
    let installation = Installation::new(GroupsSource::IdToken);
    let settings = installation.settings();
    let server = Server::new(1, None);
    let session = server.sign_in(&store, &installation).await;
    let before = server.record(&store, &session).await.unwrap();
    assert_eq!(before.role, Role::Author);
    server.wait(240);
    let provider =
        ScriptedProvider::answering(vec![Ok(token_answer(Some(id_token), "access-1", refresh))]);
    let renewals = server.renewals(&store, &provider, &installation, &settings);
    let (mut feed, mut memory) = (server.feed(&store).await, HeldSessions::new());
    let renewal = renewals
        .renew(&mut feed, &mut memory, &session)
        .await
        .unwrap();
    (renewal, server.record(&store, &session).await)
}

#[tokio::test]
async fn rol_1_7_sgn_6_2_a_change_of_role_applies_at_the_next_renewal() {
    let (renewal, kept) = renewal(RENEWED_READER, None).await;
    let Renewal::Renewed(record) = renewal else {
        panic!("renewed");
    };
    assert_eq!(record.role, Role::Reader);
    assert_eq!(record.groups.iter().collect::<Vec<_>>(), ["everyone"]);
    assert_eq!(kept, Some(record));
}

#[tokio::test]
async fn sgn_6_2_a_renewal_keeps_the_tokens_of_the_next_generation() {
    let (renewal, _) = renewal(RENEWED, Some("refresh-1")).await;
    let Renewal::Renewed(record) = renewal else {
        panic!("renewed");
    };
    assert_eq!(record.role, Role::Author);
    assert_eq!(record.tokens.generation, TokenGeneration::new(2).unwrap());
    assert_eq!(record.tokens.access_token.expose(), "access-1");
    let refresh = record.tokens.refresh_token.as_ref().map(SecretText::expose);
    assert_eq!(refresh, Some("refresh-1"));
    assert_eq!(record.tokens.access_expires, Some(after_sign_in(540)));
    let (renewal, _) = renewal_without_refresh().await;
    let Renewal::Renewed(record) = renewal else {
        panic!("renewed");
    };
    let refresh = record.tokens.refresh_token.as_ref().map(SecretText::expose);
    assert_eq!(refresh, Some(SIGN_IN_REFRESH));
}

/// The renewal whose answer has no refresh token.
async fn renewal_without_refresh() -> (Renewal, Option<SessionRecord>) {
    renewal(RENEWED, None).await
}

#[tokio::test]
async fn rol_8_2_sgn_6_2_test_case_8_a_person_removed_from_their_group_loses_access_at_renewal() {
    for token in [RENEWED_NO_GROUP, RENEWED_WITHOUT_GROUPS] {
        let (renewal, kept) = renewal(token, None).await;
        assert_eq!(renewal, Renewal::Ended);
        assert_eq!(kept, None);
    }
}
