//! Renewal while the server is read-only (ADM-6.6, SGN-5.3, SGN-5.4): none is claimed, so no
//! refresh token is used; one the mode met half way is written after it, without the provider;
//! and neither ends the session.

use ceyx_contracts::error::Failure;
use ceyx_storage::session::{HeldSessions, TokenGeneration};

use super::tokens::RENEWED;
use super::{Installation, MemoryStore, ScriptedProvider, Server, token_answer};
use crate::attempt::GroupsSource;
use crate::renewal::{KeptRenewal, Renewal};

/// A provider that answers one renewal, with the access token `access-1`.
fn answering() -> ScriptedProvider {
    ScriptedProvider::answering(vec![Ok(token_answer(
        Some(RENEWED),
        "access-1",
        Some("r-1"),
    ))])
}

/// The renewal `renewal` keeps.
fn kept(renewal: Renewal) -> KeptRenewal {
    match renewal {
        Renewal::Unwritten(kept) => kept,
        other => panic!("the step was not refused: {other:?}"),
    }
}

#[tokio::test]
async fn adm_6_6_sgn_5_4_a_renewal_is_not_claimed_in_read_only_mode_and_made_after_it() {
    let store = MemoryStore::default();
    let installation = Installation::new(GroupsSource::IdToken);
    let settings = installation.settings();
    let server = Server::new(1, None);
    let session = server.sign_in(&store, &installation).await;
    let provider = answering();
    let renewals = server.renewals(&store, &provider, &installation, &settings);
    let (mut feed, mut memory) = (server.feed(&store).await, HeldSessions::new());
    server.wait(240);
    store.read_only_after(0);
    let refused = renewals.renew(&mut feed, &mut memory, &session).await;
    assert_eq!(refused.unwrap_err().code_text(), "CYX_STO_READ_ONLY");
    assert!(provider.requests().is_empty(), "no refresh token is used");
    assert!(server.record(&store, &session).await.is_some());
    store.writable();
    let renewed = renewals.renew(&mut feed, &mut memory, &session).await;
    assert!(matches!(renewed, Ok(Renewal::Renewed(_))), "{renewed:?}");
}

#[tokio::test]
async fn adm_6_6_sgn_5_4_a_renewal_the_mode_met_half_way_is_written_after_it() {
    let store = MemoryStore::default();
    let installation = Installation::new(GroupsSource::IdToken);
    let settings = installation.settings();
    let server = Server::new(1, None);
    let session = server.sign_in(&store, &installation).await;
    let provider = answering();
    let renewals = server.renewals(&store, &provider, &installation, &settings);
    let (mut feed, mut memory) = (server.feed(&store).await, HeldSessions::new());
    server.wait(240);
    store.read_only_after(1);
    let first = renewals.renew(&mut feed, &mut memory, &session).await;
    let held = kept(first.unwrap());
    assert!(!format!("{held:?}").contains("access-1"), "SGN-1.3");
    // Longer than the ID token of the answer lives: it is not checked again.
    server.wait(3_600);
    let still = renewals
        .write_kept(&mut feed, &mut memory, &session, held)
        .await;
    let held = kept(still.unwrap());
    store.writable();
    let written = renewals
        .write_kept(&mut feed, &mut memory, &session, held.clone())
        .await;
    let Ok(Renewal::Renewed(record)) = written else {
        panic!("{written:?}");
    };
    assert_eq!(record.tokens.access_token.expose(), "access-1");
    assert_eq!(record.tokens.generation, TokenGeneration::new(2).unwrap());
    assert_eq!(server.record(&store, &session).await, Some(record.clone()));
    assert_eq!(provider.requests().len(), 1, "the provider is asked once");
    let again = renewals
        .write_kept(&mut feed, &mut memory, &session, held)
        .await;
    assert_eq!(again.unwrap(), Renewal::Renewed(record), "written once");
}

#[tokio::test]
async fn sgn_4_3_adm_6_6_a_kept_renewal_of_a_session_that_ended_is_not_written() {
    let store = MemoryStore::default();
    let installation = Installation::new(GroupsSource::IdToken);
    let settings = installation.settings();
    let server = Server::new(1, None);
    let session = server.sign_in(&store, &installation).await;
    let provider = answering();
    let renewals = server.renewals(&store, &provider, &installation, &settings);
    let (mut feed, mut memory) = (server.feed(&store).await, HeldSessions::new());
    server.wait(240);
    store.read_only_after(1);
    let first = renewals.renew(&mut feed, &mut memory, &session).await;
    let held = kept(first.unwrap());
    store.writable();
    super::contested::end(&server, &store, &session).await;
    let ended = renewals
        .write_kept(&mut feed, &mut HeldSessions::new(), &session, held)
        .await;
    assert_eq!(ended.unwrap(), Renewal::Ended);
}

#[tokio::test]
async fn adm_6_6_sgn_5_5_only_the_read_only_mode_keeps_a_renewal() {
    let store = MemoryStore::default();
    let installation = Installation::new(GroupsSource::IdToken);
    let settings = installation.settings();
    let server = Server::new(1, None);
    let session = server.sign_in(&store, &installation).await;
    let provider = answering();
    let renewals = server.renewals(&store, &provider, &installation, &settings);
    let (mut feed, mut memory) = (server.feed(&store).await, HeldSessions::new());
    server.wait(240);
    store.failing_after(1, Failure::internal());
    let failed = renewals.renew(&mut feed, &mut memory, &session).await;
    assert_eq!(failed, Err(Failure::internal()));
}
