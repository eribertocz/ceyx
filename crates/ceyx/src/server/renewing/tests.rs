//! Which sessions the server keeps renewed, and when it looks at each again (SGN-5.3, SGN-5.5,
//! SGN-1.2). The renewals themselves run against the real `ceyx serve` in
//! `conformance/security/test_renewal.py`.

use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, ManualClock, WallTime};
use ceyx_contracts::document::Node;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{SessionsSessionDevice, SessionsSessionKind};
use ceyx_events::SessionLifetimes;
use ceyx_index::session::{SessionEntry, SessionPerson};
use ceyx_roles::{Groups, Role};
use ceyx_sign_in::accipiter_token::TokenAcceptance;
use ceyx_sign_in::attempt::SecretText;
use ceyx_sign_in::renewal::Renewal;
use ceyx_sign_in::session::{SessionRecord, SessionTokens};
use ceyx_storage::session::{SessionIdentifier, TokenGeneration};

use super::tracked::{LOOK_EVERY, RenewedSessions, Waiting};

/// The instant the manual clock starts at, in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_200_000_000_000;

/// The idle time of the tests: 5 minutes.
const IDLE: Duration = Duration::from_mins(5);

/// The lifetimes of the tests.
const LIFETIMES: SessionLifetimes = SessionLifetimes {
    idle: IDLE,
    longest: Duration::from_hours(12),
    warn_idle: Duration::from_mins(2),
    warn_longest: Duration::from_mins(5),
};

/// The session of the identifier of the bytes `byte`, started and last used at `at`.
fn session(byte: u8, at: WallTime) -> (SessionIdentifier, SessionRecord) {
    let record = SessionRecord {
        entry: SessionEntry {
            person: SessionPerson::new(
                "https://issuer.example".to_owned(),
                "invented-person-0001".to_owned(),
            ),
            sid: None,
            kind: SessionsSessionKind::Person,
            started: at,
        },
        role: Role::Reader,
        groups: Groups::from_claim(Some(&Node::List(vec![Node::Text(
            "invented-readers".to_owned(),
        )]))),
        device: SessionsSessionDevice::Computer,
        last_used: at,
        tokens: SessionTokens {
            access_token: SecretText::new("invented-access-token-0001".to_owned()),
            refresh_token: Some(SecretText::new("invented-refresh-token-0001".to_owned())),
            access_expires: None,
            generation: TokenGeneration::FIRST,
            acceptance: TokenAcceptance::Accepted,
        },
        openings: Vec::new(),
    };
    (SessionIdentifier::from_bytes([byte; 32]), record)
}

/// The manual clock of the tests.
fn clock() -> ManualClock {
    ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS))
}

/// How many sessions are due on `clock`.
fn due_count(renewing: &RenewedSessions, clock: &ManualClock) -> usize {
    renewing
        .due(clock.monotonic(), clock.wall_time(), &LIFETIMES)
        .len()
}

#[test]
fn sgn_5_3_a_session_met_on_a_request_is_looked_at_at_once_then_every_second() {
    let clock = clock();
    let renewing = RenewedSessions::default();
    let (identifier, record) = session(1, clock.wall_time());
    renewing
        .track(&identifier, &record, clock.monotonic())
        .unwrap();
    renewing
        .track(&identifier, &record, clock.monotonic())
        .unwrap();
    let [looked] =
        <[_; 1]>::try_from(renewing.due(clock.monotonic(), clock.wall_time(), &LIFETIMES))
            .ok()
            .unwrap();
    assert_eq!(looked.waiting, Waiting::Due);
    renewing
        .answered(looked, Ok(Renewal::NotDue), clock.monotonic())
        .unwrap();
    assert_eq!(due_count(&renewing, &clock), 0);
    clock.advance(LOOK_EVERY.checked_sub(Duration::from_millis(1)).unwrap());
    assert_eq!(due_count(&renewing, &clock), 0);
    clock.advance(Duration::from_millis(1));
    assert_eq!(due_count(&renewing, &clock), 1);
}

#[test]
fn sgn_5_5_a_session_ended_by_its_renewal_or_given_by_no_server_is_no_longer_kept() {
    let clock = clock();
    let renewing = RenewedSessions::default();
    for (byte, outcome) in [
        (1, Ok(Renewal::Ended)),
        (2, Err(Failure::new(ErrorCode::SIGN_REQUIRED))),
    ] {
        let (identifier, record) = session(byte, clock.wall_time());
        renewing
            .track(&identifier, &record, clock.monotonic())
            .unwrap();
        let looked = renewing
            .due(clock.monotonic(), clock.wall_time(), &LIFETIMES)
            .into_iter()
            .next()
            .unwrap();
        renewing
            .answered(looked, outcome, clock.monotonic())
            .unwrap();
        assert_eq!(renewing.count(), 0);
    }
}

#[test]
fn sgn_5_5_after_a_failure_of_storage_the_session_waits_as_it_did() {
    let clock = clock();
    let renewing = RenewedSessions::default();
    let (identifier, record) = session(1, clock.wall_time());
    renewing
        .track(&identifier, &record, clock.monotonic())
        .unwrap();
    let looked = renewing
        .due(clock.monotonic(), clock.wall_time(), &LIFETIMES)
        .into_iter()
        .next()
        .unwrap();
    renewing
        .answered(
            looked,
            Err(Failure::new(ErrorCode::STO_CORRUPT)),
            clock.monotonic(),
        )
        .unwrap();
    assert_eq!(renewing.count(), 1);
    clock.advance(LOOK_EVERY);
    let again = renewing.due(clock.monotonic(), clock.wall_time(), &LIFETIMES);
    assert_eq!(again.len(), 1);
    assert!(again.iter().all(|looked| looked.waiting == Waiting::Due));
}

#[test]
fn sgn_1_2_a_session_ended_by_time_is_never_renewed() {
    let clock = clock();
    let renewing = RenewedSessions::default();
    let (identifier, record) = session(1, clock.wall_time());
    renewing
        .track(&identifier, &record, clock.monotonic())
        .unwrap();
    clock.advance(IDLE.checked_sub(Duration::from_millis(1)).unwrap());
    assert_eq!(due_count(&renewing, &clock), 1);
    clock.advance(Duration::from_millis(1));
    assert_eq!(due_count(&renewing, &clock), 0);
    assert_eq!(renewing.count(), 0);
}

#[test]
fn sgn_1_2_a_request_that_moves_last_used_keeps_the_session_renewed() {
    let clock = clock();
    let renewing = RenewedSessions::default();
    let (identifier, record) = session(1, clock.wall_time());
    renewing
        .track(&identifier, &record, clock.monotonic())
        .unwrap();
    clock.advance(IDLE.checked_sub(Duration::from_secs(1)).unwrap());
    let used = SessionRecord {
        last_used: clock.wall_time(),
        ..record
    };
    renewing
        .track(&identifier, &used, clock.monotonic())
        .unwrap();
    clock.advance(Duration::from_secs(2));
    assert_eq!(due_count(&renewing, &clock), 1);
}

#[test]
fn adm_6_6_sgn_4_8_a_renewal_does_not_take_away_a_use_kept_in_memory() {
    let clock = clock();
    let renewing = RenewedSessions::default();
    let (identifier, written) = session(1, clock.wall_time());
    clock.advance(IDLE.checked_sub(Duration::from_secs(1)).unwrap());
    let used = SessionRecord {
        last_used: clock.wall_time(),
        ..written.clone()
    };
    renewing
        .track(&identifier, &used, clock.monotonic())
        .unwrap();
    let looked = renewing
        .due(clock.monotonic(), clock.wall_time(), &LIFETIMES)
        .remove(0);
    renewing
        .answered(looked, Ok(Renewal::Renewed(written)), clock.monotonic())
        .unwrap();
    clock.advance(Duration::from_secs(2));
    assert_eq!(due_count(&renewing, &clock), 1);
}
