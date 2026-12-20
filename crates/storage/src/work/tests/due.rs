//! The tests of when the next step of each work is due (CON-53.4).

use std::time::Duration;

use ceyx_contracts::generated::Date;

use super::super::{
    CleaningDue, CleaningPhase, VerificationPhase, Work, WorkStep, cleaning_due, day_close_due,
    read_work, snapshots_due, verification_due,
};
use super::{at, name, take};
use crate::removal::tests::ports::Ports;
use crate::sequence::ContentName;
use crate::sequence::tests::fake_store::FakeStore;

/// Ten minutes, `storage.snapshot_every` of these tests.
const TEN_MINUTES: Duration = Duration::from_mins(10);

#[tokio::test]
async fn con_53_4_snapshots_are_due_at_once_then_after_the_period_or_the_records() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let empty = read_work(&store, Work::Snapshots).await.unwrap();
    assert!(snapshots_due(&ports.clock, &empty, TEN_MINUTES, 0, 5_000).unwrap());
    let held = take(&store, &ports, &WorkStep::Snapshots { snapshot: name(1) }).await;
    ports.wait(9 * 60);
    assert!(!snapshots_due(&ports.clock, &held, TEN_MINUTES, 4_999, 5_000).unwrap());
    assert!(snapshots_due(&ports.clock, &held, TEN_MINUTES, 5_000, 5_000).unwrap());
    ports.wait(2 * 60);
    assert!(snapshots_due(&ports.clock, &held, TEN_MINUTES, 4_999, 5_000).unwrap());
}

#[tokio::test]
async fn con_53_4_a_day_close_whose_turn_stopped_is_due_again_11_minutes_later() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let day = Date::parse("2026-06-30").unwrap();
    ports.clock.set_wall_time(at("2026-07-01T00:09:00Z"));
    let empty = read_work(&store, Work::DayClose).await.unwrap();
    assert!(!day_close_due(&ports.clock, &empty, &day).unwrap());
    ports.clock.set_wall_time(at("2026-07-01T00:10:00Z"));
    assert!(day_close_due(&ports.clock, &empty, &day).unwrap());
    let held = take(&store, &ports, &WorkStep::DayClose { day: day.clone() }).await;
    ports.clock.set_wall_time(at("2026-07-01T00:15:00Z"));
    assert!(!day_close_due(&ports.clock, &held, &day).unwrap());
    ports.clock.set_wall_time(at("2026-07-01T00:21:00Z"));
    assert!(day_close_due(&ports.clock, &held, &day).unwrap());
    let next = Date::parse("2026-07-01").unwrap();
    assert!(!day_close_due(&ports.clock, &held, &next).unwrap());
}

/// The cleaning step due on `store` at `instant`, with a removal wait and a period of 24 hours.
async fn cleaning_at(store: &FakeStore, ports: &Ports, instant: &str) -> CleaningDue {
    let day = Duration::from_hours(24);
    ports.clock.set_wall_time(at(instant));
    let held = read_work(store, Work::Cleaning).await.unwrap();
    cleaning_due(store, &ports.clock, &held, day, day)
        .await
        .unwrap()
}

/// The cleaning step of `phase` naming `condemned`.
const fn cleaning(phase: CleaningPhase, condemned: ContentName) -> WorkStep {
    WorkStep::Cleaning { phase, condemned }
}

#[tokio::test]
async fn con_53_4_a_condemn_at_01_00_is_followed_by_its_delete_after_the_removal_wait() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let first = cleaning_at(&store, &ports, "2026-12-10T00:30:00Z").await;
    assert_eq!(first, CleaningDue::Condemn);
    ports.clock.set_wall_time(at("2026-12-10T01:00:00Z"));
    take(&store, &ports, &cleaning(CleaningPhase::Condemn, name(4))).await;
    let early = cleaning_at(&store, &ports, "2026-12-11T00:59:00Z").await;
    assert_eq!(early, CleaningDue::NotYet);
    let due = cleaning_at(&store, &ports, "2026-12-11T01:01:00Z").await;
    assert_eq!(due, CleaningDue::Delete(name(4)));
}

#[tokio::test]
async fn con_53_4_after_a_delete_the_next_condemn_waits_the_period_since_the_last_condemn() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    ports.clock.set_wall_time(at("2026-12-10T01:00:00Z"));
    take(&store, &ports, &cleaning(CleaningPhase::Condemn, name(4))).await;
    ports.clock.set_wall_time(at("2026-12-11T01:01:00Z"));
    take(&store, &ports, &cleaning(CleaningPhase::Delete, name(4))).await;
    let early = cleaning_at(&store, &ports, "2026-12-11T00:59:00Z").await;
    assert_eq!(early, CleaningDue::NotYet);
    let due = cleaning_at(&store, &ports, "2026-12-11T01:00:00Z").await;
    assert_eq!(due, CleaningDue::Condemn);
}

#[tokio::test]
async fn con_53_4_the_next_verification_start_is_due_only_after_the_period() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let every = Duration::from_hours(24 * 30);
    let empty = read_work(&store, Work::Verification).await.unwrap();
    assert!(
        verification_due(&store, &ports.clock, &empty, every)
            .await
            .unwrap()
    );
    take(
        &store,
        &ports,
        &WorkStep::Verification(VerificationPhase::Start),
    )
    .await;
    ports.wait(60);
    let held = take(
        &store,
        &ports,
        &WorkStep::Verification(VerificationPhase::Done { damaged: 2 }),
    )
    .await;
    ports.wait(30 * 86_400 - 61);
    assert!(
        !verification_due(&store, &ports.clock, &held, every)
            .await
            .unwrap()
    );
    ports.wait(1);
    assert!(
        verification_due(&store, &ports.clock, &held, every)
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn sto_7_4_every_failure_of_the_store_while_work_is_read_taken_or_due_is_answered() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    take(
        &store,
        &ports,
        &WorkStep::Verification(VerificationPhase::Start),
    )
    .await;
    take(
        &store,
        &ports,
        &WorkStep::Verification(VerificationPhase::Done { damaged: 0 }),
    )
    .await;
    let every = Duration::from_hours(1);
    let due = async |cut: &dyn crate::store::ObjectStore| {
        let held = read_work(cut, Work::Verification).await?;
        verification_due(cut, &ports.clock, &held, every).await
    };
    assert!(crate::removal::tests::ports::every_cut(&store, due).await > 2);
    let taken = async |cut: &dyn crate::store::ObjectStore| {
        let held = read_work(cut, Work::Verification).await?;
        let start = WorkStep::Verification(VerificationPhase::Start);
        super::super::take_work(&ports.writer(cut), &held, &start).await
    };
    assert!(crate::removal::tests::ports::every_cut(&store, taken).await > 2);
    let store = FakeStore::default();
    take(
        &store,
        &ports,
        &WorkStep::Cleaning {
            phase: CleaningPhase::Condemn,
            condemned: name(1),
        },
    )
    .await;
    take(
        &store,
        &ports,
        &WorkStep::Cleaning {
            phase: CleaningPhase::Delete,
            condemned: name(1),
        },
    )
    .await;
    let cleaning = async |cut: &dyn crate::store::ObjectStore| {
        let held = read_work(cut, Work::Cleaning).await?;
        cleaning_due(cut, &ports.clock, &held, every, every).await
    };
    assert!(crate::removal::tests::ports::every_cut(&store, cleaning).await > 2);
}
