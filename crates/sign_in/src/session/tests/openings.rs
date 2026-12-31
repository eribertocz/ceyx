//! The openings kept with a session (CON-9.10, CON-9.11, STO-7.9, SGN-5.6).

use std::time::Duration;

use ceyx_accipiter_client::{SessionIdentifier, SessionTicket};
use ceyx_contracts::document::{Identifier, Node};
use ceyx_contracts::generated::{Identity, Instant, OpeningSession, OpeningSessionKind};
use ceyx_storage::sequence::{SequenceName, StepHolding};
use ceyx_storage::session::HeldSessions;

use super::{Setup, after_now, read_only_refusal};
use crate::accipiter_token::TokenAcceptance;
use crate::session::{
    MOST_OPENINGS, OpeningChange, SessionRecord, StoredOpening, change_opening, keep_opening,
};

/// The opening `open`, last used `seconds` after the sign-in.
fn opening(open: &str, seconds: i64) -> StoredOpening {
    let instant = |text: &str| Instant::parse(text).unwrap();
    StoredOpening {
        open: open.to_owned(),
        dashboard: Identifier::parse("d_sales").unwrap(),
        version: Identity::parse(&format!("sha256:{}", "3f".repeat(32))).unwrap(),
        ticket: SessionTicket::new("ticket-that-must-not-show".to_owned()),
        session: SessionIdentifier("s-1".to_owned()),
        model: "sales@7".to_owned(),
        description: OpeningSession {
            ends_at: instant("2027-01-15T16:00:00Z"),
            expiry_shortened: false,
            has_live_tables: true,
            kind: OpeningSessionKind::Current,
            publication: "m_1".to_owned(),
            published_at: instant("2027-01-15T05:00:00Z"),
            reference_time: instant("2027-01-15T08:00:00Z"),
            time_zone: "America/La_Paz".to_owned(),
        },
        last_used: after_now(seconds),
    }
}

/// The `open` of each of `openings`.
fn opens(openings: &[StoredOpening]) -> Vec<&str> {
    openings.iter().map(|held| held.open.as_str()).collect()
}

#[tokio::test]
async fn con_9_11_an_opening_made_on_one_server_is_read_by_another() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let sequence = created.session.sequence().unwrap();
    let mut elsewhere = HeldSessions::new();
    let sessions = setup.sessions();
    let before = sessions.live_named(&mut elsewhere, &sequence).await;
    assert_eq!(before.unwrap().openings, []);
    let kept = opening("o-1", 0);
    let change = |record: &mut SessionRecord| {
        keep_opening(&mut record.openings, opening("o-1", 0), after_now(0));
        true
    };
    let written = sessions
        .change_named(&mut feed, &mut memory, &sequence, &change)
        .await
        .unwrap();
    assert_eq!(written.openings, std::slice::from_ref(&kept));
    // STO-7.9: the other server holds the session, and reads it again before it says "not found".
    let held = sessions.live_named(&mut elsewhere, &sequence).await;
    assert_eq!(held.unwrap().openings, []);
    elsewhere.read_again_named(&sequence);
    let read = sessions.live_named(&mut elsewhere, &sequence).await;
    assert_eq!(read.unwrap().openings, [kept]);
}

#[tokio::test]
async fn con_9_11_a_change_is_made_again_on_the_step_another_server_took() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let sequence = created.session.sequence().unwrap();
    let (sessions, mut elsewhere) = (setup.sessions(), HeldSessions::new());
    sessions
        .live_named(&mut elsewhere, &sequence)
        .await
        .unwrap();
    for (memory, open) in [(&mut memory, "o-1"), (&mut elsewhere, "o-2")] {
        let change = |record: &mut SessionRecord| {
            keep_opening(&mut record.openings, opening(open, 0), after_now(0));
            true
        };
        sessions
            .change_named(&mut feed, memory, &sequence, &change)
            .await
            .unwrap();
    }
    let record = sessions.live_named(&mut elsewhere, &sequence).await;
    assert_eq!(opens(&record.unwrap().openings), ["o-1", "o-2"]);
}

#[tokio::test]
async fn con_9_10_a_session_that_ended_has_no_opening_and_takes_none() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let sequence = created.session.sequence().unwrap();
    let sessions = setup.sessions();
    let nothing = |_: &mut SessionRecord| false;
    let steps = setup.store.0.lock().unwrap().objects.len();
    sessions
        .change_named(&mut feed, &mut memory, &sequence, &nothing)
        .await
        .unwrap();
    assert_eq!(setup.store.0.lock().unwrap().objects.len(), steps);
    setup.clock.advance(Duration::from_hours(2));
    let idle = sessions.live_named(&mut memory, &sequence).await;
    assert_eq!(idle.unwrap_err().code_text(), "CYX_SIGN_SESSION_ENDED");
    sessions
        .end_named(&mut feed, &mut memory, &sequence)
        .await
        .unwrap();
    let ended = sessions
        .change_named(&mut feed, &mut memory, &sequence, &|_| true)
        .await;
    assert_eq!(ended.unwrap_err().code_text(), "CYX_SIGN_SESSION_ENDED");
    assert_ne!(read_only_refusal().code_text(), "CYX_SIGN_SESSION_ENDED");
}

#[test]
fn con_9_10_an_opening_ends_30_minutes_after_its_last_use_and_the_oldest_makes_room() {
    let held = opening("o-1", 0);
    assert!(!held.has_ended(after_now(1_799)));
    assert!(held.has_ended(after_now(1_800)));
    assert!(!held.writes_use(after_now(299)));
    assert!(held.writes_use(after_now(300)));
    let mut openings = vec![opening("ended", 0), opening("again", 1_000)];
    keep_opening(&mut openings, opening("again", 1_800), after_now(1_800));
    assert_eq!(opens(&openings), ["again"]);
    for index in 1..MOST_OPENINGS {
        let next = opening(&format!("o-{index}"), 1_801);
        keep_opening(&mut openings, next, after_now(1_801));
    }
    assert_eq!(openings.len(), MOST_OPENINGS);
    keep_opening(&mut openings, opening("last", 1_802), after_now(1_802));
    assert_eq!(openings.len(), MOST_OPENINGS);
    assert!(!opens(&openings).contains(&"again"), "used longest ago");
}

#[test]
fn con_9_11_con_9_15_a_change_of_an_opening_touches_nothing_another_one_changed() {
    let with = |ticket: &str, seconds| StoredOpening {
        ticket: SessionTicket::new(ticket.to_owned()),
        ..opening("o-1", seconds)
    };
    let reopened = |from: &str, to: &str| OpeningChange::Reopened {
        from: SessionTicket::new(from.to_owned()),
        opening: Box::new(with(to, 0)),
    };
    let used = |seconds| OpeningChange::Used(after_now(seconds));
    let mut openings = vec![with("first", 0), opening("o-2", 0)];
    // Opened again and used at once: neither undoes the other, in any order.
    assert!(change_opening(&mut openings, "o-1", &used(400)));
    assert!(change_opening(
        &mut openings,
        "o-1",
        &reopened("first", "second")
    ));
    assert_eq!(openings[0], with("second", 400));
    assert!(change_opening(&mut openings, "o-1", &used(800)));
    assert_eq!(openings[0], with("second", 800));
    // A use from before, and a session opened again in the place of one that is no longer there.
    assert!(!change_opening(&mut openings, "o-1", &used(700)));
    assert!(!change_opening(
        &mut openings,
        "o-1",
        &reopened("first", "third")
    ));
    assert_eq!(openings, [with("second", 800), opening("o-2", 0)]);
    // One that was closed does not come back.
    assert!(!change_opening(&mut openings, "o-3", &used(900)));
    assert_eq!(opens(&openings), ["o-1", "o-2"]);
}

#[tokio::test]
async fn sgn_5_6_the_ticket_is_kept_as_a_token_is() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let created = setup.create(&mut feed, &mut HeldSessions::new()).await;
    let mut record = created.session.record().clone();
    record.openings = vec![opening("o-1", 0)];
    record.tokens.acceptance = TokenAcceptance::Accepted;
    let shown = format!("{record:?}");
    assert!(
        shown.contains("o-1") && !shown.contains("ticket-that"),
        "{shown}"
    );
    let StepHolding::State(body) = record.step().unwrap().holding else {
        panic!("a state step");
    };
    assert_eq!(SessionRecord::read(&body), Some(record));
    let broken = body;
    let Node::Object(fields) = &broken.as_read else {
        panic!("an object");
    };
    let place = fields.iter().position(|field| field.0 == "openings");
    let place = place.unwrap();
    let Node::List(openings) = fields[place].1.clone() else {
        panic!("a list");
    };
    let with = |name: &str| {
        let mut opening = openings[0].clone();
        let Node::Object(members) = &mut opening else {
            panic!("an object");
        };
        for member in members.iter_mut().filter(|member| member.0 == name) {
            member.1 = Node::List(Vec::new());
        }
        Node::List(vec![opening])
    };
    let no_opening = Node::List(vec![Node::Text("no opening".to_owned())]);
    // The name of a member, and whether it is a truth value: neither is taken from another type.
    for openings in [
        no_opening,
        Node::Text("no list".to_owned()),
        with("open"),
        with("expiry_shortened"),
    ] {
        let mut broken = broken.clone();
        if let Node::Object(fields) = &mut broken.as_read {
            fields[place].1 = openings;
        }
        assert_eq!(SessionRecord::read(&broken), None);
    }
}

#[tokio::test]
async fn con_9_11_a_session_that_is_not_there_or_does_not_open_takes_no_change() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let sequence = created.session.sequence().unwrap();
    let sessions = setup.sessions();
    let nobody = SequenceName::new("sessions/none").unwrap();
    let change = |record: &mut SessionRecord| {
        keep_opening(&mut record.openings, opening("o-1", 0), after_now(0));
        true
    };
    let missing = sessions
        .change_named(&mut feed, &mut memory, &nobody, &change)
        .await;
    assert_eq!(missing.unwrap_err().code_text(), "CYX_SIGN_SESSION_ENDED");
    let missing = sessions.live_named(&mut memory, &nobody).await;
    assert_eq!(missing.unwrap_err().code_text(), "CYX_SIGN_SESSION_ENDED");
    // The last use this server kept in memory is that of the session too (STO-7.1).
    let created = created.session.identifier();
    memory.keep_use(created, after_now(60)).unwrap();
    let live = sessions.live_named(&mut memory, &sequence).await;
    assert_eq!(live.unwrap().last_used, after_now(60));
    // Another server takes the next step with one that does not open.
    let before = setup.store.objects();
    let mut elsewhere = HeldSessions::new();
    sessions
        .live_named(&mut elsewhere, &sequence)
        .await
        .unwrap();
    sessions
        .change_named(&mut feed, &mut memory, &sequence, &change)
        .await
        .unwrap();
    let after = setup.store.objects();
    let mut written = after.keys().filter(|name| !before.contains_key(*name));
    let step = written.find(|name| name.starts_with(sequence.as_str()));
    let step = step.unwrap();
    setup.store.take(step);
    setup.store.taken_first(step, b"not a sealed step".to_vec());
    let refused = sessions
        .change_named(&mut feed, &mut elsewhere, &sequence, &change)
        .await;
    assert_eq!(refused.unwrap_err().code_text(), "CYX_SIGN_SESSION_ENDED");
}
