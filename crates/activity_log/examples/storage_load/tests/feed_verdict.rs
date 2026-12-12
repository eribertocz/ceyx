//! The verdicts of STO-12.8, STO-12.11 and STO-12.13 on invented measures (cases 1 to 3 of
//! #195).

use std::time::Duration;

use crate::delayed_store::Requests;
use crate::feed_verdict::{
    ActsTally, ChangesTally, IdleServer, verdict_of_acts, verdict_of_changes, verdict_of_idle,
};

/// 1 000 latencies of 100 ms whose highest is `highest`: the 99.9th percentile is the
/// 999th, so two of them are `highest`.
fn latencies(highest: Duration) -> Vec<Option<Duration>> {
    let mut latencies = vec![Some(Duration::from_millis(100)); 998];
    latencies.extend([Some(highest), Some(highest)]);
    latencies
}

/// A tally of STO-12.8 with `latencies` and no violation.
fn changes(latencies: Vec<Option<Duration>>) -> ChangesTally {
    ChangesTally {
        latencies,
        violations: 0,
        act_failures: Vec::new(),
    }
}

#[test]
fn sto_12_8_a_99_9th_percentile_of_5_000_ms_passes() {
    let row = verdict_of_changes(&changes(latencies(Duration::from_secs(5))));
    assert_eq!(row.failures, Vec::<String>::new());
    assert_eq!(
        row.measured,
        "STO-12.8 measured: 1000 latencies, p99.9 5000 ms, 0 violations"
    );
}

#[test]
fn sto_12_8_a_99_9th_percentile_of_5_001_ms_fails() {
    let row = verdict_of_changes(&changes(latencies(Duration::from_millis(5_001))));
    assert_eq!(
        row.failures,
        ["seen on the others within 5 seconds at the 99.9th percentile: 5001 ms"]
    );
}

#[test]
fn sto_12_8_one_latency_missing_fails() {
    let mut measured = latencies(Duration::from_secs(5));
    measured.push(None);
    let row = verdict_of_changes(&changes(measured));
    assert_eq!(
        row.failures,
        ["none missing 60 seconds after the last act: 1 missing"]
    );
}

#[test]
fn sto_12_8_one_violation_of_sto_5_10_fails() {
    let mut tally = changes(latencies(Duration::from_secs(5)));
    tally.violations = 1;
    let row = verdict_of_changes(&tally);
    assert_eq!(
        row.failures,
        ["none honored against STO-5.10: 1 violations"]
    );
}

/// A tally of STO-12.11 that passes: 100 acts of 100 ms, every index within 1 second, 20
/// writes of each kind in a second.
fn good_acts() -> ActsTally {
    ActsTally {
        act_times: vec![Duration::from_millis(100); 100],
        index_times: vec![Some(Duration::from_secs(1)); 100],
        feed_failures: 0,
        identity_changes: 0,
        most_feed_writes: 20,
        most_chain_writes: 20,
        act_failures: Vec::new(),
    }
}

#[test]
fn sto_12_11_all_good_passes() {
    let row = verdict_of_acts(&good_acts());
    assert_eq!(row.failures, Vec::<String>::new());
    assert_eq!(
        row.measured,
        "STO-12.11 measured: 100 acts, p95 100 ms, most feed writes in a second 20, most chain \
         writes in a second 20, latest index 1000 ms"
    );
}

#[test]
fn sto_12_11_each_failed_must_is_named() {
    let mut changed = good_acts();
    changed.identity_changes = 1;
    let mut late = good_acts();
    late.index_times[7] = Some(Duration::from_millis(5_001));
    let mut slow = good_acts();
    slow.act_times = vec![Duration::from_millis(500); 100];
    let mut busy = good_acts();
    busy.most_feed_writes = 21;
    let expected = [
        (
            changed,
            "no feed write fails by competition: 0 failed, 1 identity changed",
        ),
        (
            late,
            "every index the same within 5 seconds: 1 acts later or missing",
        ),
        (slow, "an act under 500 ms at the 95th percentile: 500 ms"),
        (busy, "at most 20 feed objects per second and server: 21"),
    ];
    for (tally, failure) in expected {
        assert_eq!(verdict_of_acts(&tally).failures, [failure]);
    }
}

/// Three servers of 1 800 rounds and 360 steps found in 60 minutes, each with the requests of server 1 changed by
/// `change`.
fn idle(change: impl Fn(&mut Requests)) -> Vec<IdleServer> {
    let requests = Requests {
        reads: 9_360,
        creates: 180,
        ..Requests::default()
    };
    let mut first = requests;
    change(&mut first);
    [first, requests, requests]
        .into_iter()
        .map(|requests| IdleServer {
            rounds: 1_800,
            steps_found: 360,
            minutes: 60,
            requests,
        })
        .collect()
}

#[test]
fn sto_12_13_9_360_reads_180_writes_and_no_list_in_1_800_rounds_and_360_steps_found_pass() {
    let row = verdict_of_idle(&idle(|_| {}));
    assert_eq!(row.failures, Vec::<String>::new());
    assert_eq!(
        row.measured,
        "STO-12.13 measured: per server 1800 rounds, 360 steps found, 9360 reads, 180 writes, 0 \
         lists; 1800 rounds, 360 steps found, 9360 reads, 180 writes, 0 lists; 1800 rounds, 360 \
         steps found, 9360 reads, 180 writes, 0 lists"
    );
}

#[test]
fn sto_12_13_one_read_one_write_or_one_list_too_many_fails() {
    type Change = fn(&mut Requests);
    let cases: [(Change, &str); 3] = [
        (
            |requests| requests.reads += 1,
            "server 1 at most 9360 reads for 1800 rounds and 360 steps found: 9361",
        ),
        (
            |requests| requests.creates += 1,
            "server 1 at most 180 writes in 60 minutes: 181",
        ),
        (|requests| requests.lists = 1, "server 1 no list: 1"),
    ];
    for (change, failure) in cases {
        assert_eq!(verdict_of_idle(&idle(change)).failures, [failure]);
    }
}
