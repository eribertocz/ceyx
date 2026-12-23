//! Renewal of a session that is not what this server read, or that another server changed
//! meanwhile (SGN-5.3 to SGN-5.5, STO-7.2, STO-7.6): a session no server gave, a void one, one
//! that does not open, one without a refresh token, one ended while watched or held, and the
//! step of the renewal another server took first.

use ceyx_contracts::error::ErrorCode;
use ceyx_index::session::session_end_body;
use ceyx_storage::sequence::{NewStep, StepHolding, StepNumber, StepPlace};
use ceyx_storage::session::{
    HeldSessions, SealedRead, SessionIdentifier, SessionKeys, TokenGeneration, claim_sequence,
};

use super::super::claim::claim_step;
use super::tokens::RENEWED;
use super::{Installation, MemoryStore, ScriptedProvider, Server, after_sign_in, token_answer};
use crate::attempt::GroupsSource;
use crate::renewal::Renewal;

/// Another key of `keys.sessions`: the bytes 0x40 to 0x5f.
const OTHER_KEY: &str = "404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f";

/// The server `number`, whose steps are sealed under [`OTHER_KEY`].
fn other_keys_server(number: u8) -> Server {
    Server {
        keys: SessionKeys::from_configured(&[OTHER_KEY.as_bytes()]).unwrap(),
        ..Server::new(number, None)
    }
}

/// The step that ends a session.
fn end_step() -> NewStep {
    NewStep {
        holding: StepHolding::State(session_end_body()),
        record_id: None,
        claim: None,
    }
}

/// Writes `step` after the last step of `session` in `store` from `server`, then lets another
/// server create it first: this server's next write of that number finds it taken. Answers the
/// name of its object.
async fn taken_next(
    server: &Server,
    store: &MemoryStore,
    session: &SessionIdentifier,
    step: NewStep,
) -> String {
    let steps = server.sessions(store).steps;
    let sequence = session.sequence().unwrap();
    let SealedRead::Found(last) = steps.end(&sequence, None).await.unwrap() else {
        panic!("the session has a step");
    };
    let before = store.names("");
    steps
        .write(&sequence, Some(&last), step)
        .await
        .unwrap()
        .unwrap();
    let mut written = store.names("");
    written.retain(|name| !before.contains(name));
    let name = written.remove(0);
    let bytes = store.take(&name);
    store.taken_first(&name, bytes);
    name
}

/// Writes the step that ends `session` after its last step in `store`, from `server`.
pub(super) async fn end(server: &Server, store: &MemoryStore, session: &SessionIdentifier) {
    let steps = server.sessions(store).steps;
    let sequence = session.sequence().unwrap();
    let SealedRead::Found(last) = steps.end(&sequence, None).await.unwrap() else {
        panic!("the session has a step");
    };
    steps
        .write(&sequence, Some(&last), end_step())
        .await
        .unwrap()
        .unwrap();
}

/// Renews `session` on `server` with `provider`, with a new memory.
async fn renew(
    server: &Server,
    store: &MemoryStore,
    provider: &ScriptedProvider,
    session: &SessionIdentifier,
) -> Renewal {
    let installation = Installation::new(GroupsSource::IdToken);
    let settings = installation.settings();
    let renewals = server.renewals(store, provider, &installation, &settings);
    let mut feed = server.feed(store).await;
    renewals
        .renew(&mut feed, &mut HeldSessions::new(), session)
        .await
        .unwrap()
}

#[tokio::test]
async fn sgn_5_3_a_session_no_server_gave_or_a_void_one_is_refused() {
    let store = MemoryStore::default();
    let installation = Installation::new(GroupsSource::IdToken);
    let settings = installation.settings();
    let server = Server::new(1, None);
    let provider = ScriptedProvider::default();
    let renewals = server.renewals(&store, &provider, &installation, &settings);
    let mut feed = server.feed(&store).await;
    let session = SessionIdentifier::from_bytes([7; 32]);
    let absent = renewals
        .renew(&mut feed, &mut HeldSessions::new(), &session)
        .await;
    assert_eq!(
        absent.unwrap_err().code_text(),
        ErrorCode::SIGN_REQUIRED.as_str()
    );
    let sequence = session.sequence().unwrap();
    let void = NewStep {
        holding: StepHolding::Void(StepPlace {
            sequence: sequence.clone(),
            number: StepNumber::FIRST,
        }),
        record_id: None,
        claim: None,
    };
    let steps = server.sessions(&store).steps;
    steps.write(&sequence, None, void).await.unwrap().unwrap();
    let never = renewals
        .renew(&mut feed, &mut HeldSessions::new(), &session)
        .await;
    assert_eq!(
        never.unwrap_err().code_text(),
        ErrorCode::SIGN_REQUIRED.as_str()
    );
}

#[tokio::test]
async fn sgn_5_3_sto_7_6_a_session_whose_step_does_not_open_ends() {
    let store = MemoryStore::default();
    let installation = Installation::new(GroupsSource::IdToken);
    let session = other_keys_server(2).sign_in(&store, &installation).await;
    let server = Server::new(1, None);
    server.wait(240);
    let provider = ScriptedProvider::default();
    let renewal = renew(&server, &store, &provider, &session).await;
    assert!(matches!(renewal, Renewal::Ended), "{renewal:?}");
    assert!(provider.requests().is_empty());
}

#[tokio::test]
async fn sgn_5_4_sto_7_6_a_claim_that_does_not_open_ends_the_session() {
    let store = MemoryStore::default();
    let installation = Installation::new(GroupsSource::IdToken);
    let server = Server::new(1, None);
    let session = server.sign_in(&store, &installation).await;
    server.wait(240);
    let claim = claim_sequence(&session, TokenGeneration::FIRST).unwrap();
    let other = other_keys_server(2);
    let step = claim_step(after_sign_in(240)).unwrap();
    let steps = other.sessions(&store).steps;
    steps.write(&claim, None, step).await.unwrap().unwrap();
    let provider = ScriptedProvider::default();
    let renewal = renew(&server, &store, &provider, &session).await;
    assert!(matches!(renewal, Renewal::Ended), "{renewal:?}");
    assert_eq!(server.record(&store, &session).await, None);
    assert!(provider.requests().is_empty());
}

#[tokio::test]
async fn sgn_5_5_a_session_without_a_refresh_token_ends_after_the_live_step_another_server_wrote() {
    let store = MemoryStore::default();
    let installation = Installation::new(GroupsSource::IdToken);
    let server = Server::new(1, None);
    let session = server
        .sign_in_with(&store, installation.new_session_with(None))
        .await;
    server.wait(240);
    let record = server.record(&store, &session).await.unwrap();
    taken_next(&server, &store, &session, record.step().unwrap()).await;
    let provider = ScriptedProvider::default();
    let renewal = renew(&server, &store, &provider, &session).await;
    assert!(matches!(renewal, Renewal::Ended), "{renewal:?}");
    assert_eq!(server.record(&store, &session).await, None);
    assert!(provider.requests().is_empty());
}

#[tokio::test]
async fn sgn_5_4_sgn_5_5_a_session_ended_while_watched_or_held_is_answered_ended() {
    let store = MemoryStore::default();
    let installation = Installation::new(GroupsSource::IdToken);
    let settings = installation.settings();
    let (first, second) = (Server::new(1, None), Server::new(2, None));
    let session = first.sign_in(&store, &installation).await;
    first.wait(240);
    second.wait(240);
    let unreachable = ScriptedProvider::default();
    let Renewal::Unreachable(held) = renew(&first, &store, &unreachable, &session).await else {
        panic!("the provider cannot be reached");
    };
    let watching = second.renewals(&store, &unreachable, &installation, &settings);
    let (mut feed, mut memory) = (second.feed(&store).await, HeldSessions::new());
    let Renewal::Watching(watched) = watching
        .renew(&mut feed, &mut memory, &session)
        .await
        .unwrap()
    else {
        panic!("the second server waits for the claim of the first");
    };
    end(&first, &store, &session).await;
    let watched = watching
        .watch(&mut feed, &mut memory, &session, watched)
        .await;
    assert!(matches!(watched, Ok(Renewal::Ended)), "{watched:?}");
    let renewals = first.renewals(&store, &unreachable, &installation, &settings);
    let mut feed = first.feed(&store).await;
    let retried = renewals
        .retry(&mut feed, &mut HeldSessions::new(), &session, held)
        .await;
    assert!(matches!(retried, Ok(Renewal::Ended)), "{retried:?}");
    assert_eq!(unreachable.requests().len(), 1);
}

#[tokio::test]
async fn sgn_5_5_a_claim_held_while_another_server_renewed_is_answered_renewed() {
    let store = MemoryStore::default();
    let installation = Installation::new(GroupsSource::IdToken);
    let settings = installation.settings();
    let (first, second) = (Server::new(1, None), Server::new(2, None));
    let session = first.sign_in(&store, &installation).await;
    first.wait(240);
    second.wait(240);
    let unreachable = ScriptedProvider::default();
    let Renewal::Unreachable(held) = renew(&first, &store, &unreachable, &session).await else {
        panic!("the provider cannot be reached");
    };
    let answering = ScriptedProvider::answering(vec![Ok(token_answer(
        Some(RENEWED),
        "access-1",
        Some("r-1"),
    ))]);
    let renewals = second.renewals(&store, &answering, &installation, &settings);
    let (mut feed, mut memory) = (second.feed(&store).await, HeldSessions::new());
    let Renewal::Watching(watched) = renewals
        .renew(&mut feed, &mut memory, &session)
        .await
        .unwrap()
    else {
        panic!("the second server waits for the claim of the first");
    };
    second.wait(30);
    let renewed = renewals
        .watch(&mut feed, &mut memory, &session, watched)
        .await;
    assert!(matches!(renewed, Ok(Renewal::Renewed(_))), "{renewed:?}");
    let renewals = first.renewals(&store, &unreachable, &installation, &settings);
    let mut feed = first.feed(&store).await;
    let Renewal::Renewed(record) = renewals
        .retry(&mut feed, &mut HeldSessions::new(), &session, held)
        .await
        .unwrap()
    else {
        panic!("the first server answers the renewal of the second");
    };
    assert_eq!(record.tokens.access_token.expose(), "access-1");
    assert_eq!(unreachable.requests().len(), 1);
}

#[tokio::test]
async fn sgn_5_4_sto_7_2_the_step_of_a_renewal_another_server_took_first() {
    for taken in ["renewed", "same generation", "does not open", "ended"] {
        let store = MemoryStore::default();
        let installation = Installation::new(GroupsSource::IdToken);
        let server = Server::new(1, None);
        let session = server.sign_in(&store, &installation).await;
        server.wait(240);
        let mut record = server.record(&store, &session).await.unwrap();
        let step = match taken {
            "renewed" => {
                record.tokens.generation = TokenGeneration::new(2).unwrap();
                record.step().unwrap()
            }
            "ended" => end_step(),
            _ => record.step().unwrap(),
        };
        let name = taken_next(&server, &store, &session, step).await;
        if taken == "does not open" {
            store.taken_first(&name, b"not a sealed step".to_vec());
        }
        let provider = ScriptedProvider::answering(vec![Ok(token_answer(
            Some(RENEWED),
            "access-1",
            Some("r-1"),
        ))]);
        let renewal = renew(&server, &store, &provider, &session).await;
        match (taken, renewal) {
            ("renewed", Renewal::Renewed(record)) => {
                assert_eq!(record.tokens.access_token.expose(), "access-0");
            }
            ("same generation", Renewal::Renewed(record)) => {
                assert_eq!(record.tokens.access_token.expose(), "access-1");
                assert_eq!(server.record(&store, &session).await, Some(record));
            }
            ("does not open" | "ended", Renewal::Ended) => {}
            (taken, renewal) => panic!("{taken}: {renewal:?}"),
        }
    }
}
