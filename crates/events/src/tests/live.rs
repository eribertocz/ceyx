//! What a step of a session sends on the streams another server holds (CON-14.12, SGN-4.3,
//! SGN-7.2), and the limit of streams (CON-14.10).

use ceyx_contracts::error::{
    ErrorClass, ErrorCode, Failure, RetryAfterErrorCode, RetryAfterSeconds,
};
use ceyx_contracts::generated::Uuid;
use ceyx_index::follow::FeedSink;
use ceyx_roles::Role;
use ceyx_storage::feed::{FeedRecord, Notice};
use ceyx_storage::sequence::{SequenceName, StepNumber, StepPlace};

use super::{Session, Setup, at, event_of, groups, is_quiet, next, settle, sink};
use crate::{EventCursor, EventStreams, MOST_STREAMS};

/// Tells `streams`, as the follower does, of the notice `session_step` of the last step of
/// `session`, then reads the sessions it names.
async fn notice(setup: &Setup, streams: &EventStreams, session: &Session) {
    let number = session.last.as_ref().unwrap().number();
    let record = FeedRecord::Notice(Notice::SessionStep {
        sequence: session.sequence.clone(),
        number,
    });
    let feed = Uuid::parse("0193b0a0-0000-7000-8000-00000000000a").unwrap();
    let place = StepPlace {
        sequence: SequenceName::new(&format!("feeds/{}", feed.as_str())).unwrap(),
        number: StepNumber::FIRST,
    };
    streams.record(&feed, &place, &[record]);
    streams.read_noted(&setup.steps()).await.unwrap();
}

/// A live session of an author and the streams of server B with one stream of it open.
async fn held_by_b(
    setup: &Setup,
    seed: u8,
) -> (
    Session,
    std::sync::Arc<EventStreams>,
    tokio::sync::mpsc::UnboundedReceiver<Vec<u8>>,
) {
    let mut session = Session::new(seed);
    session.write(setup, session.record.clone()).await;
    let server_b = setup.streams();
    let (stream_sink, received) = sink();
    server_b
        .open(&setup.steps(), session.sequence.clone(), None, stream_sink)
        .await
        .unwrap();
    (session, server_b, received)
}

#[tokio::test]
async fn con_14_12_server_a_ends_a_session_whose_stream_server_b_holds() {
    let setup = Setup::new();
    let (mut session, server_b, mut received) = held_by_b(&setup, 11).await;
    session.end(&setup).await;
    notice(&setup, &server_b, &session).await;
    let (document, id, name) = event_of(&next(&mut received).await.unwrap());
    assert_eq!(name, "session_ended");
    assert_eq!(id, EventCursor::at(StepNumber::new(2).unwrap()).text());
    assert_eq!(document.id, id);
    assert_eq!(next(&mut received).await, None);
    assert_eq!(server_b.streams_of(&session.sequence).unwrap(), 0);
}

#[tokio::test]
async fn con_14_12_a_renewal_that_changes_the_role_sends_capabilities_changed() {
    let setup = Setup::new();
    let (mut session, server_b, mut received) = held_by_b(&setup, 12).await;
    session
        .change(&setup, |record| {
            record.groups = groups(&["readers"]);
            record.role = Role::Reader;
            record.tokens.generation = ceyx_storage::session::TokenGeneration::new(2).unwrap();
        })
        .await;
    notice(&setup, &server_b, &session).await;
    assert_eq!(
        event_of(&next(&mut received).await.unwrap()).2,
        "capabilities_changed"
    );
    session
        .change(&setup, |record| {
            record.groups = groups(&["readers", "finance"]);
        })
        .await;
    notice(&setup, &server_b, &session).await;
    assert_eq!(
        event_of(&next(&mut received).await.unwrap()).2,
        "capabilities_changed"
    );
    assert!(is_quiet(&mut received).await);
}

#[tokio::test]
async fn con_14_12_a_step_that_changes_only_last_used_or_the_tokens_sends_nothing() {
    let setup = Setup::new();
    let (mut session, server_b, mut received) = held_by_b(&setup, 13).await;
    session
        .change(&setup, |record| record.last_used = at(300))
        .await;
    notice(&setup, &server_b, &session).await;
    session
        .change(&setup, |record| {
            record.tokens.generation = ceyx_storage::session::TokenGeneration::new(2).unwrap();
        })
        .await;
    notice(&setup, &server_b, &session).await;
    assert!(is_quiet(&mut received).await);
    assert_eq!(server_b.streams_of(&session.sequence).unwrap(), 1);
}

#[tokio::test]
async fn con_14_12_the_server_that_wrote_the_step_reads_it_at_once_without_its_feed() {
    let setup = Setup::new();
    let (mut session, server_a, mut received) = held_by_b(&setup, 14).await;
    session.end(&setup).await;
    server_a.note_step(&session.sequence);
    server_a.read_noted(&setup.steps()).await.unwrap();
    assert_eq!(
        event_of(&next(&mut received).await.unwrap()).2,
        "session_ended"
    );
    assert_eq!(next(&mut received).await, None);
}

#[tokio::test]
async fn sgn_4_3_every_stream_of_an_ended_session_receives_session_ended_and_is_closed() {
    let setup = Setup::new();
    let (mut session, server_b, mut first) = held_by_b(&setup, 15).await;
    let (second_sink, mut second) = sink();
    server_b
        .open(&setup.steps(), session.sequence.clone(), None, second_sink)
        .await
        .unwrap();
    session.end(&setup).await;
    notice(&setup, &server_b, &session).await;
    for received in [&mut first, &mut second] {
        assert_eq!(event_of(&next(received).await.unwrap()).2, "session_ended");
        assert_eq!(next(received).await, None);
    }
}

#[tokio::test]
async fn sgn_7_2_a_back_channel_sign_out_ends_the_streams_of_its_sessions() {
    let setup = Setup::new();
    let (mut first_session, server_b, mut first) = held_by_b(&setup, 16).await;
    let mut second_session = Session::new(17);
    second_session
        .write(&setup, second_session.record.clone())
        .await;
    let (second_sink, mut second) = sink();
    server_b
        .open(
            &setup.steps(),
            second_session.sequence.clone(),
            None,
            second_sink,
        )
        .await
        .unwrap();
    first_session.end(&setup).await;
    second_session.end(&setup).await;
    notice(&setup, &server_b, &first_session).await;
    notice(&setup, &server_b, &second_session).await;
    for received in [&mut first, &mut second] {
        assert_eq!(event_of(&next(received).await.unwrap()).2, "session_ended");
        assert_eq!(next(received).await, None);
    }
}

#[tokio::test]
async fn con_14_10_a_fifth_stream_of_a_session_is_refused_with_too_many_streams() {
    let setup = Setup::new();
    let mut session = Session::new(18);
    session.write(&setup, session.record.clone()).await;
    let streams = setup.streams();
    let mut open = Vec::new();
    for _ in 0..MOST_STREAMS {
        let (stream_sink, received) = sink();
        streams
            .open(&setup.steps(), session.sequence.clone(), None, stream_sink)
            .await
            .unwrap();
        open.push(received);
    }
    let (fifth, _) = sink();
    let refused = streams
        .open(&setup.steps(), session.sequence.clone(), None, fifth)
        .await
        .unwrap_err();
    let expected = Failure::retry_after(
        RetryAfterErrorCode::EVENT_TOO_MANY_STREAMS,
        RetryAfterSeconds::new(60).unwrap(),
    );
    assert_eq!(refused, expected);
    assert_eq!(
        RetryAfterErrorCode::EVENT_TOO_MANY_STREAMS.class(),
        ErrorClass::TooManyRequests
    );
    settle().await;
    drop(open.pop());
    setup.clock.advance(std::time::Duration::from_secs(20));
    settle().await;
    let (again, _again) = sink();
    let reopened = streams
        .open(&setup.steps(), session.sequence.clone(), None, again)
        .await;
    assert!(reopened.is_ok());
}

#[tokio::test]
async fn sgn_4_3_a_stream_of_a_session_that_already_ended_is_refused() {
    let setup = Setup::new();
    let mut session = Session::new(19);
    session.write(&setup, session.record.clone()).await;
    session.end(&setup).await;
    let (stream_sink, _) = sink();
    let refused = setup
        .streams()
        .open(&setup.steps(), session.sequence.clone(), None, stream_sink)
        .await
        .unwrap_err();
    assert_eq!(refused, Failure::new(ErrorCode::SIGN_SESSION_ENDED));
}

#[tokio::test]
async fn con_33_4_adm_8_6_a_server_that_stops_ends_each_stream_with_the_comment_closing() {
    let setup = Setup::new();
    let (session, server_b, mut received) = held_by_b(&setup, 31).await;
    server_b.close();
    assert_eq!(next(&mut received).await.unwrap(), b": closing\n");
    assert_eq!(next(&mut received).await, None);
    // One opened while the server stops ends too: its receiver goes to another server.
    let (late_sink, mut late) = sink();
    server_b
        .open(&setup.steps(), session.sequence.clone(), None, late_sink)
        .await
        .unwrap();
    assert_eq!(next(&mut late).await.unwrap(), b": closing\n");
    assert_eq!(next(&mut late).await, None);
    settle().await;
    assert_eq!(server_b.streams_of(&session.sequence).unwrap(), 0);
}
