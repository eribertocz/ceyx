//! `data_published` (CON-14.7): each opening that is behind what Accipiter publishes now, told once.

use std::collections::BTreeSet;
use std::sync::Arc;

use ceyx_accipiter_client::{Changed, SessionIdentifier, SessionTicket};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::{Identity, Instant, OpeningSession, OpeningSessionKind};
use ceyx_roles::Role;
use ceyx_sign_in::session::StoredOpening;
use tokio::sync::mpsc::UnboundedReceiver;

use super::library::streaming;
use super::{Session, Setup, at, event_of, settle, sink};
use crate::{EventStreams, HeldOpening};

/// Nothing changed since a session.
const NOTHING: Changed = Changed {
    data: false,
    model: false,
};

/// The opening `open` on the publication and the model of `day`, whose session ends at `ends_at`.
fn opening(open: &str, day: u8, model: &str, ends_at: &str) -> StoredOpening {
    let instant = |text: &str| Instant::parse(text).unwrap();
    StoredOpening {
        open: identifier(open),
        dashboard: Identifier::parse("d_a").unwrap(),
        version: Identity::parse(&format!("sha256:{}", "1".repeat(64))).unwrap(),
        ticket: SessionTicket::new("ticket".to_owned()),
        session: SessionIdentifier("session".to_owned()),
        model: model.to_owned(),
        description: OpeningSession {
            ends_at: instant(ends_at),
            expiry_shortened: false,
            has_live_tables: false,
            kind: OpeningSessionKind::Current,
            publication: format!("m-{day}"),
            published_at: instant(&format!("2027-01-{day:02}T05:00:00Z")),
            reference_time: instant("2027-01-15T08:00:00Z"),
            time_zone: "UTC".to_owned(),
        },
        last_used: at(0),
    }
}

/// The identifier of the opening that the tests name `open`: 22 characters of base64url.
fn identifier(open: &str) -> String {
    format!("{open:A<22}")
}

/// An hour after the sessions of the tests start.
const LATER: &str = "2027-01-15T09:00:00Z";

/// A session of `seed` with `openings` and its stream.
async fn viewing(
    setup: &Setup,
    streams: &Arc<EventStreams>,
    seed: u8,
    openings: Vec<StoredOpening>,
) -> (Session, UnboundedReceiver<Vec<u8>>) {
    let (mut session, received) = streaming(setup, streams, seed, Role::Reader, &["sales"]).await;
    session
        .change(setup, |record| record.openings = openings)
        .await;
    streams.note_step(&session.sequence);
    streams.read_noted(&setup.steps()).await.unwrap();
    (session, received)
}

/// The opening and what is newer of each event received, until quiet.
async fn told(received: &mut UnboundedReceiver<Vec<u8>>) -> Vec<(String, String)> {
    settle().await;
    let mut told = Vec::new();
    while let Ok(message) = received.try_recv() {
        let (document, _, name) = event_of(&message);
        assert_eq!(name, "data_published");
        let newer = document.newer.unwrap();
        told.push((newer.open, newer.changed.as_str().to_owned()));
    }
    told
}

/// What a stream is told of the opening `open`.
fn newer(open: &str, changed: &str) -> (String, String) {
    (identifier(open), changed.to_owned())
}

#[tokio::test]
async fn con_14_9_con_14_7_cases_16_and_38_each_opening_behind_is_told_once_what_is_newer() {
    let setup = Setup::new();
    let streams = setup.streams();
    let openings = vec![
        opening("old", 13, "v1", LATER),
        opening("new", 14, "v1", LATER),
    ];
    let (_ana, mut ana) = viewing(&setup, &streams, 81, openings).await;
    let other = vec![opening("other", 14, "v1", LATER)];
    let (_berto, mut berto) = viewing(&setup, &streams, 82, other).await;
    let newest = || streams.newest_opening(&BTreeSet::new()).unwrap().unwrap().1;
    assert_eq!(newest().publication, "m-14");
    // An opening that pinned an older publication than the newest session is behind it.
    streams.news_told(newest(), NOTHING).unwrap();
    assert_eq!(told(&mut ana).await, [newer("old", "data")]);
    assert_eq!(told(&mut berto).await, []);
    streams.news_told(newest(), NOTHING).unwrap();
    assert_eq!(told(&mut ana).await, []);
    // The model changed for every one, and the oldest lacks the data too.
    let model = Changed {
        data: false,
        model: true,
    };
    streams.news_told(newest(), model).unwrap();
    let expected = [newer("old", "both"), newer("new", "model")];
    assert_eq!(told(&mut ana).await, expected);
    assert_eq!(told(&mut berto).await, [newer("other", "model")]);
}

#[tokio::test]
async fn con_14_7_a_stream_that_opens_compares_again_with_the_last_news() {
    let setup = Setup::new();
    let streams = setup.streams();
    let openings = vec![
        opening("old", 13, "v1", LATER),
        opening("new", 14, "v1", LATER),
    ];
    let (mut session, _first) = viewing(&setup, &streams, 83, openings).await;
    let newest = streams.newest_opening(&BTreeSet::new()).unwrap().unwrap();
    streams.news_told(newest.1, NOTHING).unwrap();
    // One opened after that answer knows more than it.
    let newer_one = opening("newest", 15, "v2", LATER);
    session
        .change(&setup, |record| record.openings.push(newer_one))
        .await;
    let (stream_sink, mut second) = sink();
    let sequence = session.sequence.clone();
    streams
        .open(&setup.steps(), sequence, None, stream_sink)
        .await
        .unwrap();
    assert_eq!(told(&mut second).await, [newer("old", "data")]);
}

#[tokio::test]
async fn con_14_7_the_news_are_asked_with_the_newest_session_that_lives() {
    let setup = Setup::new();
    let streams = setup.streams();
    assert_eq!(streams.newest_opening(&BTreeSet::new()).unwrap(), None);
    let ended = opening("ended", 14, "v1", "2027-01-15T07:59:59Z");
    let mut past = opening("past", 14, "v1", LATER);
    past.description.kind = OpeningSessionKind::Past;
    let refused = opening("refused", 13, "v1", LATER);
    let openings = vec![ended, past, refused, opening("lives", 12, "v1", LATER)];
    let (session, mut received) = viewing(&setup, &streams, 84, openings).await;
    let newest = |except: &[&str]| {
        let key = |open: &&str| HeldOpening::of(&opening(open, 13, "v1", LATER)).session_key();
        let except = except.iter().map(key).collect();
        streams.newest_opening(&except).unwrap()
    };
    let (sequence, first) = newest(&[]).unwrap();
    assert_eq!(
        (sequence, &first.open),
        (session.sequence, &identifier("refused"))
    );
    let (_, second) = newest(&["refused"]).unwrap();
    assert_eq!(second.open, identifier("lives"));
    assert_eq!(newest(&["refused", "lives"]), None);
    // A session opened again in the same opening is another one, not refused yet.
    let before = HeldOpening::of(&opening("refused", 13, "v1", "2027-01-15T08:30:00Z"));
    let except = BTreeSet::from([before.session_key()]);
    let found = streams.newest_opening(&except).unwrap().unwrap();
    assert_eq!(found.1.open, identifier("refused"));
    // A past moment has nothing newer.
    let changed = Changed {
        data: true,
        model: false,
    };
    streams.news_told(first, changed).unwrap();
    let expected = [newer("refused", "data"), newer("lives", "data")];
    assert_eq!(told(&mut received).await, expected);
}
