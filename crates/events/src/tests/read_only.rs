//! What the streams of a server hear of its read-only mode (REL-6.4, ADM-6.6).

use std::sync::Arc;

use ceyx_contracts::generated::EventDocument;
use ceyx_roles::Role;
use ceyx_storage::sequence::StepNumber;
use tokio::sync::mpsc::UnboundedReceiver;

use super::{Session, Setup, event_of, is_quiet, next, sink};
use crate::{EventCursor, EventStreams};

/// The `id` of step `number`.
fn id(number: u64) -> String {
    EventCursor::at(StepNumber::new(number).unwrap()).text()
}

/// Opens in `streams` a stream of `session` for a receiver that gave `last`.
async fn opened(
    setup: &Setup,
    streams: &Arc<EventStreams>,
    session: &Session,
    last: Option<&[u8]>,
) -> UnboundedReceiver<Vec<u8>> {
    let (stream_sink, received) = sink();
    streams
        .open(&setup.steps(), session.sequence.clone(), last, stream_sink)
        .await
        .unwrap();
    received
}

/// The next event of `received`.
async fn event(received: &mut UnboundedReceiver<Vec<u8>>) -> EventDocument {
    event_of(&next(received).await.unwrap()).0
}

/// A setup and a live session of it whose role changed at step 2.
async fn changed_once(seed: u8) -> (Setup, Session) {
    let setup = Setup::new();
    let mut session = Session::new(seed);
    session.write(&setup, session.record.clone()).await;
    session
        .change(&setup, |record| record.role = Role::Reader)
        .await;
    (setup, session)
}

#[tokio::test]
async fn rel_6_4_each_change_of_mode_is_sent_once_on_every_stream_the_server_holds() {
    let (setup, session) = changed_once(31).await;
    let (server, other) = (setup.streams(), setup.streams());
    let mut first = opened(&setup, &server, &session, None).await;
    let mut second = opened(&setup, &server, &session, None).await;
    let mut elsewhere = opened(&setup, &other, &session, None).await;
    for mode in [true, true, false, false] {
        server.read_only_changed(mode).unwrap();
    }
    for received in [&mut first, &mut second] {
        for mode in [true, false] {
            let sent = event(received).await;
            assert_eq!(sent.event.as_str(), "read_only_changed");
            assert_eq!(sent.read_only, Some(mode));
            assert_eq!(sent.id, id(2));
        }
        assert!(is_quiet(received).await);
    }
    assert!(is_quiet(&mut elsewhere).await);
}

#[tokio::test]
async fn rel_6_4_a_stream_opened_while_read_only_starts_with_it_before_what_it_missed() {
    let (setup, session) = changed_once(32).await;
    let server = setup.streams();
    server.read_only_changed(true).unwrap();
    let from = id(1);
    let mut received = opened(&setup, &server, &session, Some(from.as_bytes())).await;
    let first = event(&mut received).await;
    assert_eq!(first.read_only, Some(true));
    assert_eq!(
        first.id, from,
        "a receiver cut off here still misses step 2"
    );
    let missed = event(&mut received).await;
    assert_eq!(missed.event.as_str(), "capabilities_changed");
    assert_eq!((missed.id, missed.read_only), (id(2), None));
    assert!(is_quiet(&mut received).await);
}

#[tokio::test]
async fn rel_6_4_the_id_of_the_first_event_is_the_step_reached_or_the_first_when_unreadable() {
    let (setup, session) = changed_once(33).await;
    let server = setup.streams();
    server.read_only_changed(true).unwrap();
    let mut fresh = opened(&setup, &server, &session, None).await;
    assert_eq!(event(&mut fresh).await.id, id(2));
    let mut unreadable = opened(&setup, &server, &session, Some(b"?")).await;
    assert_eq!(event(&mut unreadable).await.id, id(1));
    assert_eq!(event(&mut unreadable).await.event.as_str(), "resync");
}

#[tokio::test]
async fn rel_6_4_a_change_of_mode_is_not_replayed_and_a_server_that_writes_says_nothing() {
    let (setup, session) = changed_once(34).await;
    let server = setup.streams();
    server.read_only_changed(true).unwrap();
    server.read_only_changed(false).unwrap();
    let from = id(2);
    for last in [None, Some(from.as_bytes())] {
        let mut received = opened(&setup, &server, &session, last).await;
        assert!(is_quiet(&mut received).await);
    }
}
