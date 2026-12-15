//! One renewal at a time across servers (SGN-5.4).

use ceyx_storage::session::{HeldSessions, SealedRead, TokenGeneration};

use super::tokens::RENEWED;
use super::{Installation, MemoryStore, ScriptedProvider, Server, token_answer};
use crate::attempt::GroupsSource;
use crate::renewal::Renewal;

#[tokio::test]
async fn sgn_5_4_test_case_9_two_servers_renew_the_same_session_at_once_one_renewal() {
    let store = MemoryStore::default();
    let installation = Installation::new(GroupsSource::IdToken);
    let settings = installation.settings();
    let (first, second) = (Server::new(1, None), Server::new(2, None));
    let session = first.sign_in(&store, &installation).await;
    first.wait(240);
    second.wait(240);
    let mut second_memory = HeldSessions::new();
    let unused = ScriptedProvider::default();
    let steps = second.renewals(&store, &unused, &installation, &settings);
    let read = second_memory
        .session(&steps.sessions.steps, &session)
        .await
        .unwrap();
    assert!(matches!(read, SealedRead::Found(_)));
    let first_provider = ScriptedProvider::answering(vec![Ok(token_answer(
        Some(RENEWED),
        "access-1",
        Some("r-1"),
    ))]);
    let first_renewals = first.renewals(&store, &first_provider, &installation, &settings);
    let mut first_feed = first.feed(&store).await;
    let renewed = first_renewals
        .renew(&mut first_feed, &mut HeldSessions::new(), &session)
        .await
        .unwrap();
    assert!(matches!(renewed, Renewal::Renewed(_)));
    let second_provider = ScriptedProvider::default();
    let second_renewals = second.renewals(&store, &second_provider, &installation, &settings);
    let mut second_feed = second.feed(&store).await;
    let Renewal::Watching(watched) = second_renewals
        .renew(&mut second_feed, &mut second_memory, &session)
        .await
        .unwrap()
    else {
        panic!("the second server waits for the claim of the first");
    };
    let Renewal::Renewed(record) = second_renewals
        .watch(&mut second_feed, &mut second_memory, &session, watched)
        .await
        .unwrap()
    else {
        panic!("the second server sees the renewal of the first");
    };
    assert_eq!(record.tokens.generation, TokenGeneration::new(2).unwrap());
    assert_eq!(record.tokens.access_token.expose(), "access-1");
    assert_eq!(first_provider.requests().len(), 1);
    assert!(second_provider.requests().is_empty());
    assert_eq!(store.names("renewal_claims/").len(), 1);
}

#[tokio::test]
async fn sgn_5_4_test_case_35_the_renewing_server_stops_after_its_claim_another_renews_after_30_seconds()
 {
    let store = MemoryStore::default();
    let installation = Installation::new(GroupsSource::IdToken);
    let settings = installation.settings();
    let (first, second) = (Server::new(1, None), Server::new(2, None));
    let session = first.sign_in(&store, &installation).await;
    first.wait(240);
    second.wait(240);
    let stopped = ScriptedProvider::default();
    let first_renewals = first.renewals(&store, &stopped, &installation, &settings);
    let mut first_feed = first.feed(&store).await;
    let renewal = first_renewals
        .renew(&mut first_feed, &mut HeldSessions::new(), &session)
        .await
        .unwrap();
    assert!(matches!(renewal, Renewal::Unreachable(_)));
    let provider = ScriptedProvider::answering(vec![Ok(token_answer(
        Some(RENEWED),
        "access-1",
        Some("r-1"),
    ))]);
    let renewals = second.renewals(&store, &provider, &installation, &settings);
    let (mut feed, mut memory) = (second.feed(&store).await, HeldSessions::new());
    let mut renewal = renewals
        .renew(&mut feed, &mut memory, &session)
        .await
        .unwrap();
    for seconds in [29, 1] {
        let Renewal::Watching(watched) = renewal else {
            panic!("the second server waits: {renewal:?}");
        };
        assert!(provider.requests().is_empty());
        second.wait(seconds);
        renewal = renewals
            .watch(&mut feed, &mut memory, &session, watched)
            .await
            .unwrap();
    }
    let Renewal::Renewed(record) = renewal else {
        panic!("the second server took the claim over");
    };
    assert_eq!(record.tokens.access_token.expose(), "access-1");
    assert_eq!(second.record(&store, &session).await, Some(record));
    assert_eq!(provider.requests().len(), 1);
}
