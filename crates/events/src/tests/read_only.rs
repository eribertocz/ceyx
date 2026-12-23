//! What the streams of a server hear of its read-only mode (REL-6.4, ADM-6.6).

use std::sync::Arc;

use ceyx_contracts::generated::EventDocument;
use ceyx_roles::Role;
use ceyx_storage::sequence::StepNumber;
use tokio::sync::mpsc::UnboundedReceiver;

use super::{Session, Setup, event_of, is_quiet, next, sink_of};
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
    let (stream_sink, received) = sink_of(true);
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

/// The mode `event` says, and its `id`.
fn mode_of(event: &EventDocument) -> (Option<bool>, String) {
    assert_eq!(event.event.as_str(), "read_only_changed");
    (event.read_only, event.id.clone())
}

/// A setup and a live session of it whose role changed at steps 2, 3 and 4.
async fn changed(seed: u8) -> (Setup, Session) {
    let setup = Setup::new();
    let mut session = Session::new(seed);
    session.write(&setup, session.record.clone()).await;
    for role in [Role::Reader, Role::Administrator, Role::Author] {
        session.change(&setup, |record| record.role = role).await;
    }
    (setup, session)
}

#[tokio::test]
async fn rel_6_4_test_case_32_the_first_event_of_every_stream_says_the_mode() {
    let (setup, session) = changed(31).await;
    let server = setup.streams();
    for mode in [false, true, false] {
        server.read_only_changed(mode).unwrap();
        let mut received = opened(&setup, &server, &session, None).await;
        assert_eq!(mode_of(&event(&mut received).await), (Some(mode), id(4)));
        assert!(is_quiet(&mut received).await);
    }
}

#[tokio::test]
async fn rel_6_4_test_case_32_it_comes_before_the_3_events_missed_and_moves_no_cursor_past_them() {
    let (setup, session) = changed(32).await;
    let server = setup.streams();
    let from = id(1);
    for mode in [false, true] {
        server.read_only_changed(mode).unwrap();
        let mut received = opened(&setup, &server, &session, Some(from.as_bytes())).await;
        assert_eq!(
            mode_of(&event(&mut received).await),
            (Some(mode), from.clone()),
            "a receiver cut off here still misses the 3"
        );
        for number in [2, 3, 4] {
            let missed = event(&mut received).await;
            assert_eq!(missed.event.as_str(), "capabilities_changed");
            assert_eq!((missed.id, missed.read_only), (id(number), None));
        }
        assert!(is_quiet(&mut received).await);
    }
}

#[tokio::test]
async fn rel_6_4_before_a_resync_a_receiver_cut_off_gets_it_again() {
    let (setup, session) = changed(33).await;
    let server = setup.streams();
    let ahead = id(9);
    for (last, first) in [(&b"?"[..], id(1)), (ahead.as_bytes(), ahead.clone())] {
        let mut received = opened(&setup, &server, &session, Some(last)).await;
        assert_eq!(mode_of(&event(&mut received).await), (Some(false), first));
        assert_eq!(event(&mut received).await.event.as_str(), "resync");
    }
}

#[tokio::test]
async fn rel_6_4_each_change_of_mode_is_sent_once_on_every_stream_the_server_holds() {
    let (setup, session) = changed(34).await;
    let (server, other) = (setup.streams(), setup.streams());
    let mut first = opened(&setup, &server, &session, None).await;
    let mut second = opened(&setup, &server, &session, None).await;
    let mut elsewhere = opened(&setup, &other, &session, None).await;
    for mode in [false, true, true, false, false] {
        server.read_only_changed(mode).unwrap();
    }
    for received in [&mut first, &mut second] {
        for mode in [false, true, false] {
            assert_eq!(mode_of(&event(received).await), (Some(mode), id(4)));
        }
        assert!(is_quiet(received).await);
    }
    assert_eq!(event(&mut elsewhere).await.read_only, Some(false));
    assert!(is_quiet(&mut elsewhere).await);
}
