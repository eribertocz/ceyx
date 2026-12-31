//! The retries of PRF-5.

use std::collections::VecDeque;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, ManualClock, WallTime};

use super::support::{ana, ask, client_of, neighbor, of_ceyx, session, started};
use crate::retry_budget::RetryBudget;
use crate::{Accipiter, Retries};

/// The retries `made` and `refused`.
const fn retries(made: u32, refused: u32) -> Retries {
    Retries { made, refused }
}

#[tokio::test]
async fn prf_5_1_adm_4_2_test_case_23_two_retries_each_after_the_stated_wait_then_the_error() {
    let (laboratory, _, _) = started();
    // The least and the most of the random part.
    let (client, clock) = client_of(&laboratory.address, true, &[0, 0, 255, 255]);
    let session = session(&client, &ana()).await;
    laboratory
        .refuses("query", "ACC_EXC_SOURCE_UNAVAILABLE", 2)
        .await;
    let called = ask(&client, &session).await;
    assert_eq!(called.report.retries, retries(2, 0));
    assert_eq!(called.report.waited, Duration::from_millis(4_999));
    assert_eq!(neighbor(called).upstream.code, "ACC_EXC_SOURCE_UNAVAILABLE");
    assert_eq!(clock.waits(), [2_000, 2_999]);
    assert_eq!(laboratory.requests("query").await, 3);
}

#[tokio::test]
async fn prf_5_1_a_short_fault_is_not_noticed() {
    let (laboratory, client, clock) = started();
    let session = session(&client, &ana()).await;
    let refusal = r#"{"refusal":{"code":"ACC_LIM_QUEUE_FULL","retry_after_seconds":10}}"#;
    let failure = format!(r#"{{"operation":"query","times":1,"fault":{refusal}}}"#);
    laboratory
        .case(&format!(r#"{{"failures":[{failure}]}}"#))
        .await;
    let called = ask(&client, &session).await;
    assert!(called.outcome.is_ok());
    assert_eq!(called.report.retries, retries(1, 0));
    assert_eq!(clock.waits(), [12_500]);
}

#[tokio::test]
async fn prf_5_1_con_13_11_the_retries_fit_in_15_seconds_and_no_wait_is_shortened() {
    // The random part is a quarter of the wait: 10 s wait 12.5 s, 12 s wait 15 s, 13 s over 15 s.
    for (seconds, made) in [(6, 2), (7, 1), (10, 1), (12, 1), (13, 0), (30, 0)] {
        let (laboratory, client, clock) = started();
        laboratory
            .refuses("capabilities", "ACC_LIM_OVERLOADED", seconds)
            .await;
        let called = client.capabilities(&ana()).await;
        assert_eq!(called.report.retries, retries(made, 0), "{seconds} s");
        let total: u128 = clock.waits().iter().sum();
        assert!(total <= 15_000, "{seconds} s: {total}");
        let error = neighbor(called);
        assert_eq!(error.retry_after.unwrap().get(), seconds);
    }
}

#[tokio::test]
async fn con_13_11_adm_4_2_test_case_12_what_waits_in_the_queue_or_says_its_time_is_not_retried() {
    let (laboratory, client, clock) = started();
    let session = session(&client, &ana()).await;
    for code in [
        "ACC_LIM_CONCURRENCY",
        "ACC_LIM_RATE",
        "ACC_LIM_QUOTA",
        "ACC_JOB_USER_QUOTA",
    ] {
        laboratory.refuses("query", code, 1).await;
        let called = ask(&client, &session).await;
        assert_eq!(called.report.retries, Retries::default(), "{code}");
        assert_eq!(neighbor(called).upstream.code, code);
    }
    assert!(clock.waits().is_empty());
    assert_eq!(laboratory.requests("query").await, 4);
}

#[tokio::test]
async fn err_3_7_no_other_failure_is_tried_again() {
    let (laboratory, client, clock) = started();
    let session = session(&client, &ana()).await;
    for code in ["ACC_INTERNAL", "ACC_REC_CANCELLED", "ACC_SES_EXPIRED"] {
        laboratory.refuses("query", code, 1).await;
        assert_eq!(ask(&client, &session).await.report.retries, retries(0, 0));
    }
    laboratory.fails("query", r#""unreachable""#).await;
    let failure = of_ceyx(ask(&client, &session).await);
    assert_eq!(failure.code_text(), "CYX_ADM_NEIGHBOR_UNAVAILABLE");
    assert_eq!(laboratory.requests("query").await, 4);
    assert!(clock.waits().is_empty());
}

#[tokio::test]
async fn prf_5_1_without_randomness_there_is_no_retry() {
    let (laboratory, _, _) = started();
    let (client, _) = client_of(&laboratory.address, true, &[]);
    laboratory
        .refuses("capabilities", "ACC_LIM_OVERLOADED", 1)
        .await;
    let called = client.capabilities(&ana()).await;
    assert_eq!(called.report.retries, retries(0, 0));
    assert_eq!(neighbor(called).upstream.code, "ACC_LIM_OVERLOADED");
}

#[test]
fn prf_5_4_the_retries_are_a_tenth_of_the_requests_and_never_fewer_than_ten_are_allowed() {
    for (requests, allowed) in [(1, 10), (20, 10), (100, 10), (200, 20)] {
        let clock = ManualClock::new(WallTime::from_unix_nanoseconds(0));
        let budget = RetryBudget::default();
        for _ in 0..requests {
            budget.count_request(clock.monotonic());
        }
        for index in 0..allowed {
            let waiting = budget.reserve(clock.monotonic());
            assert!(waiting.unwrap().take(clock.monotonic()), "{index}");
        }
        assert!(budget.reserve(clock.monotonic()).is_none(), "{requests}");
        clock.advance(Duration::from_secs(10));
        assert!(budget.reserve(clock.monotonic()).is_some());
    }
}

#[test]
fn prf_5_4_a_retry_that_waits_holds_its_place_until_it_is_sent_or_left() {
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(0));
    let budget = RetryBudget::default();
    for _ in 0..110 {
        budget.count_request(clock.monotonic());
    }
    let mut waiting: VecDeque<_> = (0..11)
        .map(|_| budget.reserve(clock.monotonic()).unwrap())
        .collect();
    assert!(budget.reserve(clock.monotonic()).is_none());
    drop(waiting.pop_back());
    waiting.push_back(budget.reserve(clock.monotonic()).unwrap());
    // The requests that allowed the eleventh left the window while it waited.
    clock.advance(Duration::from_secs(10));
    let sent = waiting
        .into_iter()
        .filter_map(|retry| retry.take(clock.monotonic()).then_some(()));
    assert_eq!(sent.count(), 10);
}

/// The length of the fault, and the time between two queries during it.
const FAULT: (Duration, Duration) = (Duration::from_mins(1), Duration::from_millis(50));

#[tokio::test]
async fn prf_5_4_test_case_25_a_fault_of_60_seconds_never_passes_the_budget() {
    let (laboratory, _, _) = started();
    // The wait of a retry takes no time, so that the most retries fall in the least time.
    let (client, clock) = client_of(&laboratory.address, false, &vec![0; 65_536]);
    let session = session(&client, &ana()).await;
    let limits = r#"{"requests_per_minute":1000000,"concurrent_requests":100}"#;
    let refusal = r#"{"refusal":{"code":"ACC_LIM_OVERLOADED","retry_after_seconds":1}}"#;
    let failure = format!(r#"{{"operation":"query","fault":{refusal}}}"#);
    laboratory
        .case(&format!(r#"{{"limits":{limits},"failures":[{failure}]}}"#))
        .await;
    let start = clock.monotonic();
    // The two requests that opened the session are requests to Accipiter too.
    let mut made = vec![(Duration::ZERO, 0); 2];
    let mut refused = 0;
    loop {
        let now = clock.monotonic().duration_since(start).unwrap();
        if now >= FAULT.0 {
            break;
        }
        let called = ask(&client, &session).await;
        let retries = called.report.retries;
        made.push((now, i64::from(retries.made)));
        refused += retries.refused;
        neighbor(called);
        clock.advance(FAULT.1);
    }
    let every: i64 = made.iter().map(|(_, count)| count).sum();
    let first = i64::try_from(made.len() - 2).unwrap();
    assert_eq!(laboratory.requests("query").await, first + every);
    // 200 queries in each 10 s: 20 retries at most.
    for (end, _) in &made {
        let window = made
            .iter()
            .filter(|(at, _)| at <= end && *end < *at + Duration::from_secs(10));
        let (count, sent) =
            window.fold((0, 0), |(count, sent), (_, made)| (count + made, sent + 1));
        assert!(count <= 10.max(sent / 10), "{count} of {sent} at {end:?}");
    }
    assert!((100..=120).contains(&every), "{every}");
    assert!(refused > 0);
}
