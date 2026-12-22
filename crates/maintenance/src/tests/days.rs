//! The turns of snapshots (STO-5.5, CON-53.3, CON-53.4) and of the day close (STO-8.3,
//! STO-8.4, CON-53.4).

use ceyx_activity_log::record::{Act, Door, Ended, RecordedAct, Recorder};
use ceyx_crypto::SigningKey;
use ceyx_index::snapshot::{FeedPosition, IndexContent, Positions};
use ceyx_storage::sequence::StepWriter;
use ceyx_telemetry::Metrics;

use super::{Server, settings};
use crate::{DayClosed, Snapshotted};

/// The Ed25519 key of RFC 8037, appendix A.1, as PKCS #8.
const ED25519_PKCS8: &str = "302e020100300506032b6570042204209d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";

/// The signing key of the tests.
pub(super) fn key() -> SigningKey {
    let bytes: Vec<u8> = (0..ED25519_PKCS8.len())
        .step_by(2)
        .map(|place| u8::from_str_radix(&ED25519_PKCS8[place..place + 2], 16).unwrap())
        .collect();
    SigningKey::from_pkcs8(&bytes).unwrap()
}

/// An index with no sequence, at position 1 of the feed of the server.
pub(super) fn empty_index(server: &Server) -> IndexContent {
    IndexContent {
        positions: Positions {
            registry: 1,
            feeds: vec![FeedPosition {
                server: server.writer.server.clone(),
                number: 1,
            }],
            unsettled: Vec::new(),
        },
        sequences: Vec::new(),
    }
}

/// Records a sign-in of `subject` at the time of the clock of `server`.
pub(super) async fn sign_in(server: &Server, subject: &str) {
    let recorder = Recorder::new(
        StepWriter {
            store: server.store,
            clock: server.writer.clock,
            randomness: server.writer.randomness,
            server: server.writer.server.clone(),
        },
        Metrics::disabled(),
    );
    let act = Act::of_person(
        RecordedAct::SignIn,
        "https://id.example.com",
        subject,
        Door::Browser,
        uuid::Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0001),
    )
    .unwrap();
    recorder.ended(&act, Ended::Done).await.unwrap();
}

#[tokio::test]
async fn sto_5_5_con_53_4_a_snapshot_is_due_at_once_then_after_its_interval_or_its_records() {
    let server = Server::new().await;
    let turns = server.turns(settings());
    let content = empty_index(&server);
    assert_eq!(
        turns.snapshots_turn(&content, 0).await.unwrap(),
        Snapshotted::Written
    );
    assert_eq!(server.store.names("work/snapshots/").len(), 1);
    assert_eq!(
        turns.snapshots_turn(&content, 10).await.unwrap(),
        Snapshotted::NotDue
    );
    assert_eq!(
        turns.snapshots_turn(&content, 5_000).await.unwrap(),
        Snapshotted::Written
    );
    server.clock.advance(std::time::Duration::from_mins(11));
    assert_eq!(
        turns.snapshots_turn(&content, 0).await.unwrap(),
        Snapshotted::Written
    );
    let mut too_many = empty_index(&server);
    too_many.positions.unsettled = (1..=10_001)
        .map(|number| ceyx_storage::sequence::StepPlace {
            sequence: ceyx_storage::sequence::SequenceName::new("entries/d_a").unwrap(),
            number: ceyx_storage::sequence::StepNumber::new(number).unwrap(),
        })
        .collect();
    server.clock.advance(std::time::Duration::from_mins(11));
    assert_eq!(
        turns.snapshots_turn(&too_many, 0).await.unwrap(),
        Snapshotted::NotTaken
    );
}

#[tokio::test]
async fn sto_8_4_con_53_4_the_day_of_the_first_record_closes_10_minutes_after_it_ends() {
    let server = Server::new().await;
    let turns = server.turns(settings());
    sign_in(&server, "ana").await;
    assert_eq!(
        turns.day_close_turn(&key()).await.unwrap(),
        DayClosed::NotDue
    );
    server
        .clock
        .advance(std::time::Duration::from_mins(15 * 60 + 5));
    assert_eq!(
        turns.day_close_turn(&key()).await.unwrap(),
        DayClosed::NotDue
    );
    server.clock.advance(std::time::Duration::from_mins(10));
    let day = |text: &str| ceyx_contracts::generated::Date::parse(text).unwrap();
    assert_eq!(
        turns.day_close_turn(&key()).await.unwrap(),
        DayClosed::Closed(day("2026-12-18"))
    );
    assert!(!server.store.names("activity/2026-12-18/joined").is_empty());
    assert_eq!(
        turns.day_close_turn(&key()).await.unwrap(),
        DayClosed::NotDue
    );
    server.clock.advance(std::time::Duration::from_hours(24));
    assert_eq!(
        turns.day_close_turn(&key()).await.unwrap(),
        DayClosed::Closed(day("2026-12-19"))
    );
}

#[tokio::test]
async fn sto_8_4_with_no_record_and_no_digest_the_day_before_the_clock_closes() {
    let server = Server::new().await;
    let turns = server.turns(settings());
    assert_eq!(
        turns.day_close_turn(&key()).await.unwrap(),
        DayClosed::Closed(ceyx_contracts::generated::Date::parse("2026-12-17").unwrap())
    );
}
