//! The same person at renewal (SGN-6.5), and the groups read from the user information when a
//! renewal brings no ID token (SGN-6.6).

use ceyx_http_client::Method;
use ceyx_roles::Role;
use ceyx_storage::session::HeldSessions;

use super::tokens::{RENEWED, RENEWED_OTHER_SUBJECT};
use super::{
    Installation, MemoryStore, SUBJECT, Scripted, ScriptedProvider, Server, token_answer,
    user_information,
};
use crate::attempt::GroupsSource;
use crate::renewal::Renewal;

/// The renewal, 240 seconds after the sign-in, of a session whose groups are read from
/// `groups_from`, with the provider answering `answers`; and the provider.
async fn renewal(groups_from: GroupsSource, answers: Vec<Scripted>) -> (Renewal, ScriptedProvider) {
    let store = MemoryStore::default();
    let installation = Installation::new(groups_from);
    let settings = installation.settings();
    let server = Server::new(1, None);
    let session = server.sign_in(&store, &installation).await;
    server.wait(240);
    let provider = ScriptedProvider::answering(answers);
    let renewals = server.renewals(&store, &provider, &installation, &settings);
    let (mut feed, mut memory) = (server.feed(&store).await, HeldSessions::new());
    let renewal = renewals
        .renew(&mut feed, &mut memory, &session)
        .await
        .unwrap();
    let kept = server.record(&store, &session).await;
    match &renewal {
        Renewal::Renewed(record) => assert_eq!(kept.as_ref(), Some(record)),
        _ => assert_eq!(kept, None),
    }
    (renewal, provider)
}

#[tokio::test]
async fn sgn_6_5_test_case_36_an_id_token_of_another_sub_at_renewal_ends_the_session() {
    let answers = vec![Ok(token_answer(
        Some(RENEWED_OTHER_SUBJECT),
        "access-1",
        None,
    ))];
    let (renewal, _) = renewal(GroupsSource::IdToken, answers).await;
    assert_eq!(renewal, Renewal::Ended);
}

#[tokio::test]
async fn sgn_6_5_test_case_36_user_information_of_another_sub_at_renewal_ends_the_session() {
    let answers = vec![
        Ok(token_answer(Some(RENEWED), "access-1", None)),
        Ok(user_information(
            "a1b2c3d4-person-0003",
            r#"["bi-authors"]"#,
        )),
    ];
    let (renewal, _) = renewal(GroupsSource::UserInformation, answers).await;
    assert_eq!(renewal, Renewal::Ended);
}

#[tokio::test]
async fn sgn_6_5_an_id_token_at_renewal_that_fails_a_check_ends_the_session() {
    let answers = vec![Ok(token_answer(
        Some("header.claims.signature"),
        "access-1",
        None,
    ))];
    let (renewal, _) = renewal(GroupsSource::IdToken, answers).await;
    assert_eq!(renewal, Renewal::Ended);
}

#[tokio::test]
async fn sgn_6_5_an_id_token_at_renewal_without_nonce_of_the_same_person_renews() {
    let answers = vec![Ok(token_answer(Some(RENEWED), "access-1", None))];
    let (renewal, provider) = renewal(GroupsSource::IdToken, answers).await;
    let Renewal::Renewed(record) = renewal else {
        panic!("renewed");
    };
    assert_eq!(record.entry.person.subject(), SUBJECT);
    assert_eq!(provider.requests().len(), 1);
}

#[tokio::test]
async fn sgn_6_6_test_case_37_without_id_token_the_groups_are_read_from_the_user_information() {
    let answers = vec![
        Ok(token_answer(None, "access-1", None)),
        Ok(user_information(SUBJECT, r#"["everyone"]"#)),
    ];
    let (renewal, provider) = renewal(GroupsSource::IdToken, answers).await;
    let Renewal::Renewed(record) = renewal else {
        panic!("renewed");
    };
    assert_eq!(record.role, Role::Reader);
    assert_eq!(record.groups.iter().collect::<Vec<_>>(), ["everyone"]);
    let request = &provider.requests()[1];
    assert_eq!(request.method, Method::Get);
    assert_eq!(
        request.address,
        "https://login.example.invalid/tenant/userinfo"
    );
    let bearer = request
        .headers
        .iter()
        .find(|(name, _)| name == "Authorization");
    assert_eq!(
        bearer.map(|(_, value)| value.as_slice()),
        Some(&b"Bearer access-1"[..])
    );
}

#[tokio::test]
async fn sgn_6_6_test_case_37_without_id_token_a_failed_user_information_ends_the_session() {
    let answers = vec![
        Ok(token_answer(None, "access-1", None)),
        Ok((500, String::new())),
    ];
    let (renewal, provider) = renewal(GroupsSource::IdToken, answers).await;
    assert_eq!(renewal, Renewal::Ended);
    assert_eq!(provider.requests().len(), 2);
}
