//! What time sends on a stream: the comment every 20 seconds (CON-33.3), `session_ending`
//! (CON-14.8), and the end by time (SGN-4.3); and that a stream never moves "last used"
//! (CON-33.5).

use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::Clock;
use ceyx_contracts::generated::EventDetailEnd;
use ceyx_storage::session::SealedRead;
use tokio::sync::mpsc::UnboundedReceiver;

use super::{Session, Setup, at, event_of, is_quiet, next, settle, sink};
use crate::{EventStreams, KEEP_ALIVE};

/// One hour, in seconds.
const HOUR: i128 = 3_600;

/// Moves the clock of `setup` to `seconds` after the start, and lets the streams run.
async fn advance_to(setup: &Setup, seconds: i128) {
    let left = at(seconds).unix_nanoseconds() - setup.clock.wall_time().unix_nanoseconds();
    setup
        .clock
        .advance(Duration::from_nanos(u64::try_from(left).unwrap()));
    settle().await;
}

/// The next message of `received` that is not a comment.
async fn next_event(received: &mut UnboundedReceiver<Vec<u8>>) -> Option<Vec<u8>> {
    loop {
        let message = next(received).await?;
        if message != KEEP_ALIVE {
            return Some(message);
        }
    }
}

/// Whether `received` holds only comments, once the streams ran.
async fn only_comments(received: &mut UnboundedReceiver<Vec<u8>>) -> bool {
    settle().await;
    while let Ok(message) = received.try_recv() {
        if message != KEEP_ALIVE {
            return false;
        }
    }
    true
}

/// A live session and one stream of it, opened at `seconds` after the start.
async fn open_at(
    setup: &Setup,
    seed: u8,
    seconds: i128,
) -> (Session, Arc<EventStreams>, UnboundedReceiver<Vec<u8>>) {
    let mut session = Session::new(seed);
    session.write(setup, session.record.clone()).await;
    advance_to(setup, seconds).await;
    let streams = setup.streams();
    let (stream_sink, received) = sink();
    streams
        .open(&setup.steps(), session.sequence.clone(), None, stream_sink)
        .await
        .unwrap();
    settle().await;
    (session, streams, received)
}

#[tokio::test]
async fn con_33_3_an_idle_stream_gets_a_comment_every_20_seconds_and_stays_open() {
    let setup = Setup::new();
    let (session, streams, mut received) = open_at(&setup, 21, 0).await;
    for period in 1..=3 {
        advance_to(&setup, period * 20 - 1).await;
        assert!(is_quiet(&mut received).await);
        advance_to(&setup, period * 20).await;
        assert_eq!(next(&mut received).await.unwrap(), KEEP_ALIVE);
    }
    assert!(is_quiet(&mut received).await);
    assert_eq!(streams.streams_of(&session.sequence).unwrap(), 1);
}

#[tokio::test]
async fn con_14_8_session_ending_is_sent_the_warning_time_before_the_idle_end() {
    let setup = Setup::new();
    let (_session, _streams, mut received) = open_at(&setup, 22, 0).await;
    advance_to(&setup, 2 * HOUR - 121).await;
    assert!(only_comments(&mut received).await);
    advance_to(&setup, 2 * HOUR - 120).await;
    let (document, _, name) = event_of(&next_event(&mut received).await.unwrap());
    assert_eq!(name, "session_ending");
    let detail = document.detail.unwrap();
    assert_eq!(detail.end, EventDetailEnd::Idle);
    assert_eq!(detail.seconds_left.get(), 120);
    advance_to(&setup, 2 * HOUR - 1).await;
    assert!(only_comments(&mut received).await);
}

#[tokio::test]
async fn con_14_8_session_ending_is_sent_again_at_each_connection_with_the_time_left() {
    let setup = Setup::new();
    let (_session, _streams, mut received) = open_at(&setup, 23, 2 * HOUR - 60).await;
    let (document, _, name) = event_of(&next_event(&mut received).await.unwrap());
    assert_eq!(name, "session_ending");
    assert_eq!(document.detail.unwrap().seconds_left.get(), 60);
}

#[tokio::test]
async fn con_14_8_session_ending_before_the_longest_life() {
    let setup = Setup::new();
    let mut session = Session::new(24);
    session.write(&setup, session.record.clone()).await;
    session
        .change(&setup, |record| record.last_used = at(11 * HOUR))
        .await;
    advance_to(&setup, 11 * HOUR).await;
    let streams = setup.streams();
    let (stream_sink, mut received) = sink();
    streams
        .open(&setup.steps(), session.sequence.clone(), None, stream_sink)
        .await
        .unwrap();
    advance_to(&setup, 12 * HOUR - 301).await;
    assert!(only_comments(&mut received).await);
    advance_to(&setup, 12 * HOUR - 300).await;
    let (document, _, name) = event_of(&next_event(&mut received).await.unwrap());
    assert_eq!(name, "session_ending");
    let detail = document.detail.unwrap();
    assert_eq!(detail.end, EventDetailEnd::Longest);
    assert_eq!(detail.seconds_left.get(), 300);
}

#[tokio::test]
async fn con_14_8_a_use_read_from_the_session_record_moves_the_warning() {
    let setup = Setup::new();
    let (mut session, streams, mut received) = open_at(&setup, 25, 0).await;
    session
        .change(&setup, |record| record.last_used = at(HOUR))
        .await;
    streams.note_step(&session.sequence);
    streams.read_noted(&setup.steps()).await.unwrap();
    advance_to(&setup, 3 * HOUR - 121).await;
    assert!(only_comments(&mut received).await);
    advance_to(&setup, 3 * HOUR - 120).await;
    assert_eq!(
        event_of(&next_event(&mut received).await.unwrap()).2,
        "session_ending"
    );
}

#[tokio::test]
async fn sgn_4_3_at_its_idle_end_a_session_sends_session_ended_and_its_stream_closes() {
    let setup = Setup::new();
    let (session, streams, mut received) = open_at(&setup, 26, 0).await;
    advance_to(&setup, 2 * HOUR - 120).await;
    assert_eq!(
        event_of(&next_event(&mut received).await.unwrap()).2,
        "session_ending"
    );
    advance_to(&setup, 2 * HOUR).await;
    assert_eq!(
        event_of(&next_event(&mut received).await.unwrap()).2,
        "session_ended"
    );
    assert_eq!(next(&mut received).await, None);
    settle().await;
    assert_eq!(streams.streams_of(&session.sequence).unwrap(), 0);
}

#[tokio::test]
async fn con_33_5_a_stream_never_moves_last_used_nor_keeps_a_session_alive() {
    let setup = Setup::new();
    let (session, _streams, mut received) = open_at(&setup, 27, 0).await;
    for minute in 1..=119 {
        advance_to(&setup, minute * 60).await;
    }
    let SealedRead::Found(last) = setup.steps().end(&session.sequence, None).await.unwrap() else {
        panic!("no step");
    };
    assert_eq!(last.number().get(), 1);
    advance_to(&setup, 2 * HOUR).await;
    let mut names = Vec::new();
    while let Some(message) = next_event(&mut received).await {
        names.push(event_of(&message).2);
    }
    assert_eq!(names, ["session_ending", "session_ended"]);
}

#[tokio::test]
async fn adm_6_6_con_14_8_a_use_held_in_memory_moves_the_warning_of_every_stream() {
    let setup = Setup::new();
    let (mut session, streams, mut received) = open_at(&setup, 28, 0).await;
    advance_to(&setup, HOUR).await;
    streams.used(&session.sequence, at(HOUR)).unwrap();
    // A step that records no use, written meanwhile, does not take the use away.
    session.change(&setup, |_| ()).await;
    streams.note_step(&session.sequence);
    streams.read_noted(&setup.steps()).await.unwrap();
    advance_to(&setup, 2 * HOUR + 60).await;
    assert!(only_comments(&mut received).await);
    let (stream_sink, mut second) = sink();
    streams
        .open(&setup.steps(), session.sequence.clone(), None, stream_sink)
        .await
        .unwrap();
    assert!(only_comments(&mut second).await);
    advance_to(&setup, 3 * HOUR - 120).await;
    for stream in [&mut received, &mut second] {
        let (document, _, name) = event_of(&next_event(stream).await.unwrap());
        assert_eq!(name, "session_ending");
        assert_eq!(document.detail.unwrap().seconds_left.get(), 120);
    }
}
