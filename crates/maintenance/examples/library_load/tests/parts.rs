//! The parts the rows are made of: the report, the percentiles, the points of a write, the
//! stores, the clocks and the memory of the process.

use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::Clock;
use ceyx_contracts::error::Failure;
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome};

use super::run;
use crate::memory::{peak_from_here, peak_resident_mebibytes, written};
use crate::memory_store::MemoryStore;
use crate::report::{Row, exit_code};
use crate::run::{ShiftedClock, percentile};
use crate::seeded::below;
use crate::stopping::{StopPoint, StoppingStore};

#[test]
fn sto_12_19_a_row_is_one_line_that_says_ok_or_fail_with_what_was_measured() {
    let passed = Row::new("STO-12.5", "3 ms".to_owned(), Vec::new());
    let failed = Row::new(
        "STO-12.6",
        "600 MiB".to_owned(),
        vec!["at most 512 MiB".to_owned()],
    );
    let unmeasured = Row::unmeasured("STO-12.7", &Failure::internal());
    assert_eq!(passed.line(), "ok STO-12.5: 3 ms");
    assert_eq!(
        failed.line(),
        "FAIL STO-12.6: 600 MiB; must be: at most 512 MiB"
    );
    assert_eq!(
        unmeasured.line(),
        "FAIL STO-12.7: not measured; must be: CYX_INTERNAL"
    );
    assert_eq!(exit_code(std::slice::from_ref(&passed)), 0);
    assert_eq!(exit_code(&[passed, failed]), 1);
}

#[test]
fn sto_12_5_the_95th_percentile_is_the_value_95_of_a_hundred_do_not_pass() {
    let times: Vec<Duration> = (1..=100).map(Duration::from_millis).collect();
    assert_eq!(percentile(&times, 95), Duration::from_millis(95));
    assert_eq!(percentile(&times, 100), Duration::from_millis(100));
    assert_eq!(percentile(&times[..1], 95), Duration::from_millis(1));
    assert_eq!(percentile(&[], 95), Duration::ZERO);
}

#[test]
fn sto_12_21_a_number_below_none_is_zero() {
    let run = run();
    assert_eq!(below(run.randomness, 0).unwrap(), 0);
    assert!(below(run.randomness, 7).unwrap() < 7);
}

#[test]
fn sto_12_22_the_peak_memory_of_the_process_is_read_where_the_system_says_it() {
    assert_eq!(peak_from_here().is_some(), cfg!(target_os = "linux"));
    assert_eq!(
        peak_resident_mebibytes().is_some(),
        cfg!(target_os = "linux")
    );
    assert_eq!(written(Some(7)), "7 MiB");
    assert_eq!(written(None), "unknown");
}

#[test]
fn sto_12_23_the_points_are_before_and_after_every_request_and_after_the_whole_write() {
    assert_eq!(
        StopPoint::every(2),
        [
            StopPoint::Before(1),
            StopPoint::After(1),
            StopPoint::Before(2),
            StopPoint::After(2),
            StopPoint::Done,
        ]
    );
}

/// Creates two objects in a store that stops at `point`, and answers how many the store then
/// holds and whether the server stopped.
async fn two_creates(point: StopPoint) -> (usize, bool) {
    let memory = Arc::new(MemoryStore::default());
    let inner: Arc<dyn ObjectStore> = Arc::clone(&memory) as _;
    let store = StoppingStore::new(inner, point);
    let names = ["a", "b"].map(|name| ObjectName::new(name).unwrap());
    store.start();
    let creates = async {
        for name in &names {
            store.create(name, vec![1]).await.unwrap();
        }
    };
    let stopped = tokio::select! {
        () = creates => false,
        () = store.reached() => true,
    };
    (memory.list("").await.unwrap().len(), stopped)
}

#[tokio::test]
async fn sto_12_23_a_server_stops_before_a_request_or_after_it_with_its_answer_lost() {
    assert_eq!(two_creates(StopPoint::Before(1)).await, (0, true));
    assert_eq!(two_creates(StopPoint::After(1)).await, (1, true));
    assert_eq!(two_creates(StopPoint::Before(2)).await, (1, true));
    assert_eq!(two_creates(StopPoint::After(2)).await, (2, true));
    assert_eq!(two_creates(StopPoint::Done).await, (2, false));
}

#[tokio::test]
async fn sto_12_1_an_installation_has_its_own_names_and_every_request_is_counted() {
    let run = run();
    let (one, two) = (run.installation("one"), run.installation("two"));
    let name = ObjectName::new("content/a").unwrap();
    let store = run.server_store(&one);
    assert_eq!(
        store.create(&name, vec![7]).await.unwrap(),
        CreateOutcome::Created
    );
    assert_eq!(
        store.read(&name, 10).await.unwrap(),
        ReadOutcome::Found(vec![7])
    );
    assert_eq!(
        store.list("content/").await.unwrap(),
        std::slice::from_ref(&name)
    );
    assert_eq!(two.read(&name, 10).await.unwrap(), ReadOutcome::Absent);
    store.delete(&name).await.unwrap();
    assert!(one.list("").await.unwrap().is_empty());
    assert_eq!(store.requests(), 4);
}

#[tokio::test]
async fn sto_12_9_a_server_cut_from_the_store_gets_no_answer_until_it_is_joined_again() {
    let run = run();
    let store = run.server_store(&run.installation("cut"));
    store.cut(true);
    let failure = store.list("").await.unwrap_err();
    assert_eq!(failure.code_text(), "CYX_STO_UNAVAILABLE");
    store.cut(false);
    assert!(store.list("").await.unwrap().is_empty());
}

#[test]
fn sto_9_3_a_turn_of_a_later_day_has_the_same_clock_ahead() {
    let run = run();
    let later = ShiftedClock::new(run.clock, 24);
    let ahead = later.wall_time().unix_nanoseconds() - run.clock.wall_time().unix_nanoseconds();
    let day = 24 * 3_600_000_000_000_i128;
    assert!((ahead - day).abs() < 1_000_000_000_000);
    assert!(
        later
            .monotonic()
            .duration_since(run.clock.monotonic())
            .unwrap_or_default()
            < Duration::from_mins(1)
    );
}
