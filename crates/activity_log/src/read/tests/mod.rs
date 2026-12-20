//! The tests of reading the log (CON-15.4, CON-15.5, CON-15.15, STO-8.2), on a store in memory.

use std::time::Duration;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordActedOnKind, ActivityRecordOutcome, Instant,
};
use ceyx_storage::sequence::{SequenceName, StepNumber, StepRead, read_step};

use crate::chain::tests::{MemoryStore, Ports};
use crate::day::tests::{NothingCondemned, OTHER_SERVER, id_of, item_step, steps_of};
use crate::day::{close_open_chains, join_day};
use crate::read::{Delivered, Filters, delivered, read_page};
use crate::record::tests::{act_of, person, recorder, records};
use crate::record::{ActedOn, Actor, Ended, RecordedAct};

/// The entry of the tests.
const ENTRY: &str = "01938f2a-0000-7000-8000-0000000000e1";

/// A rename of the entry by person `number`.
fn rename(number: usize) -> crate::record::Act {
    let mut act = act_of(RecordedAct::Rename, None);
    act.actor = Actor::Person(person(number));
    act.object = Some(ActedOn::Item {
        kind: ActivityRecordActedOnKind::Dashboard,
        id: ENTRY.to_owned(),
        version: None,
    });
    act
}

#[tokio::test]
async fn con_15_4_two_servers_rename_the_same_entry_one_done_and_one_not_done() {
    let store = MemoryStore::default();
    let first = Ports::new(1);
    let second = Ports::new(2);
    let first_recorder = recorder(&first, &store);
    let second_steps = steps_of(&second, &store, OTHER_SERVER);
    let second_recorder =
        crate::record::Recorder::new(second_steps, ceyx_telemetry::Metrics::disabled());
    let won = first_recorder.attempted(&rename(1)).await.unwrap();
    second_recorder.attempted(&rename(2)).await.unwrap();
    item_step(&store, &first, &format!("entries/{ENTRY}"), won.as_str()).await;
    let page = read_page(
        &store,
        &Filters {
            act: Some(ActivityRecordAct::Rename),
            ..Filters::default()
        },
        10,
    )
    .await
    .unwrap();
    let mut outcomes: Vec<_> = page.records.iter().map(|record| record.outcome).collect();
    outcomes.sort_by_key(|outcome| format!("{outcome:?}"));
    assert_eq!(
        outcomes,
        [ActivityRecordOutcome::Done, ActivityRecordOutcome::NotDone]
    );
    assert!(
        page.records
            .iter()
            .all(|record| record.outcome != ActivityRecordOutcome::Attempted)
    );
}

#[tokio::test]
async fn con_15_4_a_server_that_stops_between_the_record_and_the_step_reads_not_done() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    recorder(&ports, &store)
        .attempted(&rename(1))
        .await
        .unwrap();
    let written = records(&store).await;
    assert_eq!(
        delivered(&store, &written[1]).await.unwrap(),
        Delivered::NotDone
    );
    let entry = SequenceName::new(&format!("entries/{ENTRY}")).unwrap();
    assert_eq!(
        read_step(&store, &entry, StepNumber::FIRST).await.unwrap(),
        StepRead::Absent
    );
}

#[tokio::test]
async fn con_15_4_with_a_version_only_the_step_after_it_decides() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let sequence = format!("entries/{ENTRY}");
    item_step(
        &store,
        &ports,
        &sequence,
        "0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a00",
    )
    .await;
    let entry = SequenceName::new(&sequence).unwrap();
    let StepRead::Found(first) = read_step(&store, &entry, StepNumber::FIRST).await.unwrap() else {
        panic!("no step");
    };
    let body = &first.document().body.as_ref().unwrap().as_read;
    let bytes = ceyx_contracts::document::canonical_bytes(body);
    let version = crate::chain::tests::identity_of_bytes_for_tests(&bytes);
    let mut act = rename(1);
    act.object = Some(ActedOn::Item {
        kind: ActivityRecordActedOnKind::Dashboard,
        id: ENTRY.to_owned(),
        version: Some(version),
    });
    let writer = recorder(&ports, &store);
    let later = writer.attempted(&act).await.unwrap();
    let late = writer.attempted(&act).await.unwrap();
    item_step(&store, &ports, &sequence, later.as_str()).await;
    item_step(&store, &ports, &sequence, late.as_str()).await;
    let written = records(&store).await;
    assert_eq!(
        delivered(&store, &written[1]).await.unwrap(),
        Delivered::Done
    );
    assert_eq!(
        delivered(&store, &written[2]).await.unwrap(),
        Delivered::NotDone
    );
}

#[tokio::test]
async fn con_15_4_forget_person_is_decided_by_the_forgotten_step_of_the_person() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut act = act_of(RecordedAct::ForgetPerson, None);
    act.object = Some(ActedOn::Person(person(7)));
    recorder(&ports, &store).attempted(&act).await.unwrap();
    let written = records(&store).await;
    assert_eq!(
        delivered(&store, &written[1]).await.unwrap(),
        Delivered::NotDone
    );
}

/// Records one sign-in of person 1 and one of person 2 on each of 2026-06-29, 06-30 and 07-01,
/// at 10:00 and 10:01.
async fn three_days(store: &MemoryStore, ports: &Ports) {
    let writer = recorder(ports, store);
    for day in 0..3_i128 {
        ports.clock.set_wall_time(WallTime::from_unix_nanoseconds(
            1_782_727_200_000_000_000 + day * 86_400_000_000_000,
        ));
        for number in [1, 2] {
            let mut act = act_of(RecordedAct::SignIn, None);
            act.actor = Actor::Person(person(number));
            writer.ended(&act, Ended::Done).await.unwrap();
            ports.clock.advance(Duration::from_mins(1));
        }
    }
}

#[tokio::test]
async fn con_15_15_from_the_second_day_to_the_third_reads_only_the_second_newest_first() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    three_days(&store, &ports).await;
    let filters = Filters {
        act: Some(ActivityRecordAct::SignIn),
        from: Instant::parse("2026-06-30T00:00:00.000Z"),
        to: Instant::parse("2026-07-01T00:00:00.000Z"),
        ..Filters::default()
    };
    let page = read_page(&store, &filters, 200).await.unwrap();
    let at: Vec<_> = page
        .records
        .iter()
        .map(|record| record.at.as_str())
        .collect();
    assert_eq!(at, ["2026-06-30T10:01:00.000Z", "2026-06-30T10:00:00.000Z"]);
    assert_eq!(page.next, None);
}

#[tokio::test]
async fn con_15_15_from_and_to_compare_instants_written_with_or_without_a_fraction() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    three_days(&store, &ports).await;
    let filters = Filters {
        act: Some(ActivityRecordAct::SignIn),
        from: Instant::parse("2026-06-30T10:00:00Z"),
        to: Instant::parse("2026-06-30T10:01:00Z"),
        ..Filters::default()
    };
    let page = read_page(&store, &filters, 200).await.unwrap();
    let at: Vec<_> = page
        .records
        .iter()
        .map(|record| record.at.as_str())
        .collect();
    assert_eq!(at, ["2026-06-30T10:00:00.000Z"]);
}

#[tokio::test]
async fn con_15_5_con_15_15_one_persons_records_page_by_page_newest_first() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    three_days(&store, &ports).await;
    let closer = Ports::new(2);
    closer.to_july_1();
    let steps = steps_of(&closer, &store, OTHER_SERVER);
    for day in ["2026-06-29", "2026-06-30"] {
        close_open_chains(&steps, day).await.unwrap();
        join_day(&steps, day, &NothingCondemned).await.unwrap();
    }
    let mut filters = Filters {
        person: Some(person(2)),
        ..Filters::default()
    };
    let first = read_page(&store, &filters, 2).await.unwrap();
    let at: Vec<_> = first
        .records
        .iter()
        .map(|record| record.at.as_str())
        .collect();
    assert_eq!(at, ["2026-07-01T10:01:00.000Z", "2026-06-30T10:01:00.000Z"]);
    filters.after = first.next;
    let second = read_page(&store, &filters, 2).await.unwrap();
    let ids: Vec<_> = second.records.iter().map(id_of).collect();
    assert_eq!(second.records.len(), 1);
    assert_eq!(second.records[0].at.as_str(), "2026-06-29T10:01:00.000Z");
    assert_eq!(second.next, None);
    assert_eq!(ids.len(), 1);
    assert!(read_page(&store, &filters, 201).await.is_err());
}
