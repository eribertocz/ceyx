//! A receiver that reconnects with its last `id` (CON-14.2, CON-33.2).

use ceyx_roles::Role;
use ceyx_storage::sequence::StepNumber;
use ceyx_storage::store::ObjectStore;

use super::{Session, Setup, at, event_of, groups, is_quiet, name_of, next, sink};
use crate::{EventCursor, MOST_REPLAYED};

/// The `id` of step `number`.
fn id(number: u64) -> String {
    EventCursor::at(StepNumber::new(number).unwrap()).text()
}

/// Writes three changes of the role or the groups, each followed by a step that moves only
/// "last used": steps 2 to 7, the changes at steps 2, 4 and 6.
async fn three_changes(setup: &Setup, session: &mut Session) {
    let changes: [fn(&mut ceyx_sign_in::session::SessionRecord); 3] = [
        |record| record.role = Role::Reader,
        |record| record.groups = groups(&["authors", "finance"]),
        |record| record.role = Role::Administrator,
    ];
    for (index, change) in changes.into_iter().enumerate() {
        session.change(setup, change).await;
        let used = at(60 * (i128::try_from(index).unwrap() + 1));
        session
            .change(setup, |record| record.last_used = used)
            .await;
    }
}

#[tokio::test]
async fn con_14_2_a_stream_that_reconnects_to_another_server_receives_the_3_it_missed_once_each() {
    let setup = Setup::new();
    let mut session = Session::new(1);
    session.write(&setup, session.record.clone()).await;
    three_changes(&setup, &mut session).await;
    let other_server = setup.streams();
    let (stream_sink, mut received) = sink();
    let cursor = id(1);
    other_server
        .open(
            &setup.steps(),
            session.sequence.clone(),
            Some(cursor.as_bytes()),
            stream_sink,
        )
        .await
        .unwrap();
    for number in [2, 4, 6] {
        let (document, message_id, name) = event_of(&next(&mut received).await.unwrap());
        assert_eq!(name, "capabilities_changed");
        assert_eq!(message_id, id(number));
        assert_eq!(document.id, id(number));
    }
    assert!(is_quiet(&mut received).await);
}

#[tokio::test]
async fn con_33_2_the_server_replays_from_last_event_id_and_nothing_without_it() {
    let setup = Setup::new();
    let mut session = Session::new(2);
    session.write(&setup, session.record.clone()).await;
    three_changes(&setup, &mut session).await;
    let streams = setup.streams();
    let (from_five, mut after_five) = sink();
    let cursor = id(5);
    streams
        .open(
            &setup.steps(),
            session.sequence.clone(),
            Some(cursor.as_bytes()),
            from_five,
        )
        .await
        .unwrap();
    assert_eq!(event_of(&next(&mut after_five).await.unwrap()).1, id(6));
    assert!(is_quiet(&mut after_five).await);
    let (first, mut without) = sink();
    streams
        .open(&setup.steps(), session.sequence.clone(), None, first)
        .await
        .unwrap();
    assert!(is_quiet(&mut without).await);
}

#[tokio::test]
async fn con_14_2_a_stream_that_missed_101_events_receives_resync() {
    let setup = Setup::new();
    let mut session = Session::new(3);
    session.write(&setup, session.record.clone()).await;
    for change in 0..=MOST_REPLAYED {
        let role = if change % 2 == 0 {
            Role::Reader
        } else {
            Role::Author
        };
        session.change(&setup, |record| record.role = role).await;
    }
    let streams = setup.streams();
    let (stream_sink, mut received) = sink();
    let cursor = id(1);
    streams
        .open(
            &setup.steps(),
            session.sequence.clone(),
            Some(cursor.as_bytes()),
            stream_sink,
        )
        .await
        .unwrap();
    let (document, message_id, name) = event_of(&next(&mut received).await.unwrap());
    assert_eq!(name, "resync");
    assert_eq!(message_id, id(102));
    assert_eq!(document.id, message_id);
    assert!(is_quiet(&mut received).await);
}

#[tokio::test]
async fn con_14_2_exactly_100_missed_events_are_replayed() {
    let setup = Setup::new();
    let mut session = Session::new(4);
    session.write(&setup, session.record.clone()).await;
    for change in 0..MOST_REPLAYED {
        let role = if change % 2 == 0 {
            Role::Reader
        } else {
            Role::Author
        };
        session.change(&setup, |record| record.role = role).await;
    }
    let streams = setup.streams();
    let (stream_sink, mut received) = sink();
    let cursor = id(1);
    streams
        .open(
            &setup.steps(),
            session.sequence.clone(),
            Some(cursor.as_bytes()),
            stream_sink,
        )
        .await
        .unwrap();
    for _ in 0..MOST_REPLAYED {
        assert_eq!(
            name_of(&next(&mut received).await.unwrap()),
            "capabilities_changed"
        );
    }
    assert!(is_quiet(&mut received).await);
}

#[tokio::test]
async fn con_14_2_a_cursor_older_than_what_is_kept_not_reached_or_unreadable_receives_resync() {
    let setup = Setup::new();
    let mut session = Session::new(5);
    session.write(&setup, session.record.clone()).await;
    three_changes(&setup, &mut session).await;
    let older = session
        .sequence
        .step_object(StepNumber::new(2).unwrap())
        .unwrap();
    setup.store.delete(&older).await.unwrap();
    for cursor in [
        id(1),
        id(2),
        id(8),
        "f1:0000000000000043".to_owned(),
        String::new(),
    ] {
        let (stream_sink, mut received) = sink();
        setup
            .streams()
            .open(
                &setup.steps(),
                session.sequence.clone(),
                Some(cursor.as_bytes()),
                stream_sink,
            )
            .await
            .unwrap();
        let (_, message_id, name) = event_of(&next(&mut received).await.unwrap());
        assert_eq!(name, "resync", "{cursor}");
        assert_eq!(message_id, id(7));
        assert!(is_quiet(&mut received).await);
    }
}

#[tokio::test]
async fn con_14_2_a_receiver_that_ignores_every_event_and_asks_again_sees_the_correct_state() {
    let setup = Setup::new();
    let mut session = Session::new(6);
    session.write(&setup, session.record.clone()).await;
    let streams = setup.streams();
    let (ignored, _ignoring) = sink();
    streams
        .open(&setup.steps(), session.sequence.clone(), None, ignored)
        .await
        .unwrap();
    session
        .change(&setup, |record| record.role = Role::Reader)
        .await;
    let fresh = setup.streams();
    let (asked_again, mut received) = sink();
    fresh
        .open(&setup.steps(), session.sequence.clone(), None, asked_again)
        .await
        .unwrap();
    session
        .change(&setup, |record| record.last_used = at(30))
        .await;
    fresh.note_step(&session.sequence);
    fresh.read_noted(&setup.steps()).await.unwrap();
    assert!(is_quiet(&mut received).await);
    session
        .change(&setup, |record| record.role = Role::Author)
        .await;
    fresh.note_step(&session.sequence);
    fresh.read_noted(&setup.steps()).await.unwrap();
    let (_, message_id, name) = event_of(&next(&mut received).await.unwrap());
    assert_eq!((name.as_str(), message_id), ("capabilities_changed", id(4)));
}
