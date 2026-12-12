//! The verdicts of STO-12.8, STO-12.11 and STO-12.13 from what the run measured (STO-12.2).

use std::time::Duration;

use crate::delayed_store::Requests;
use crate::report::Row;

/// The bound of the 99.9th percentile of a change seen on the others (STO-12.8, STO-5.3).
const SEEN_BOUND: Duration = Duration::from_secs(5);

/// The bound of the 95th percentile of an act (STO-12.11): an act takes under it.
const ACT_BOUND: Duration = Duration::from_millis(500);

/// The bound of the time for every index to hold an act (STO-12.11).
const INDEX_BOUND: Duration = Duration::from_secs(5);

/// The most feed writes, and chain writes, of a server in one second (STO-12.11).
const MOST_WRITES_A_SECOND: u64 = 20;

/// The servers alive in the idle hour, N of STO-5.13.
const SERVERS_ALIVE: u64 = 3;

/// The most writes of a server per started minute at rest (STO-5.13).
const WRITES_A_MINUTE: u64 = 3;

/// What STO-12.8 measured.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ChangesTally {
    /// For each act on server 1 and each other server, the time from its answer to the moment
    /// the test index of that server took its step; `None` when it did not.
    pub(crate) latencies: Vec<Option<Duration>>,
    /// The answers `Ok` of `Follower::behind` while the last complete round started more than
    /// 10 seconds before (STO-5.10).
    pub(crate) violations: u64,
    /// The codes of the acts that failed.
    pub(crate) act_failures: Vec<String>,
}

/// What STO-12.11 measured.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ActsTally {
    /// The time of every act that answered.
    pub(crate) act_times: Vec<Duration>,
    /// For every act, the time from its answer until the last of the three indexes held its
    /// step; `None` when one never did.
    pub(crate) index_times: Vec<Option<Duration>>,
    /// The feed writes that reported a failure.
    pub(crate) feed_failures: u64,
    /// The feed writes that took a new feed identity.
    pub(crate) identity_changes: u64,
    /// The most feed writes of a server in one whole second of the row.
    pub(crate) most_feed_writes: u64,
    /// The most chain writes of a server in one whole second of the row.
    pub(crate) most_chain_writes: u64,
    /// The codes of the acts that failed.
    pub(crate) act_failures: Vec<String>,
}

/// What one server did in the idle hour (STO-12.13).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct IdleServer {
    /// The rounds that started in the hour.
    pub(crate) rounds: u64,
    /// The feed steps those rounds found.
    pub(crate) steps_found: u64,
    /// The minutes the hour started.
    pub(crate) minutes: u64,
    /// The requests of the server in the hour.
    pub(crate) requests: Requests,
}

/// The length of `items`, as a count.
fn count_of<T>(items: &[T]) -> u64 {
    u64::try_from(items.len()).unwrap_or(u64::MAX)
}

/// The percentile `per_thousand` of `times`, by nearest rank; zero without a time.
fn percentile(times: &[Duration], per_thousand: usize) -> Duration {
    let mut sorted = times.to_vec();
    sorted.sort();
    let rank = (sorted.len() * per_thousand).div_ceil(1_000);
    rank.checked_sub(1)
        .and_then(|index| sorted.get(index).copied())
        .unwrap_or_default()
}

/// The failure of the acts that did not end done, with their codes.
fn act_failure(codes: &[String]) -> Option<String> {
    (!codes.is_empty()).then(|| {
        let mut distinct: Vec<&str> = codes.iter().map(String::as_str).collect();
        distinct.sort_unstable();
        distinct.dedup();
        format!(
            "every act done: {} failed ({})",
            codes.len(),
            distinct.join(", ")
        )
    })
}

/// The row of `id` from the checks that `failed`, then `extra`, and its line of what was
/// measured.
fn row(
    id: &'static str,
    checks: Vec<(bool, String)>,
    extra: Option<String>,
    measured: String,
) -> Row {
    let mut failures: Vec<String> = checks
        .into_iter()
        .filter_map(|(failed, text)| failed.then_some(text))
        .collect();
    failures.extend(extra);
    Row {
        id,
        failures,
        measured,
        details: Vec::new(),
    }
}

/// The verdict of STO-12.8: the 99.9th percentile of the latencies at most 5 seconds, none
/// missing, no violation of STO-5.10, every act done.
pub(crate) fn verdict_of_changes(tally: &ChangesTally) -> Row {
    let seen: Vec<Duration> = tally.latencies.iter().flatten().copied().collect();
    let missing = count_of(&tally.latencies) - count_of(&seen);
    let p999 = percentile(&seen, 999);
    let checks = vec![
        (
            p999 > SEEN_BOUND,
            format!(
                "seen on the others within 5 seconds at the 99.9th percentile: {} ms",
                p999.as_millis()
            ),
        ),
        (
            missing > 0 || seen.is_empty(),
            format!("none missing 60 seconds after the last act: {missing} missing"),
        ),
        (
            tally.violations > 0,
            format!(
                "none honored against STO-5.10: {} violations",
                tally.violations
            ),
        ),
    ];
    let measured = format!(
        "STO-12.8 measured: {} latencies, p99.9 {} ms, {} violations",
        count_of(&tally.latencies),
        p999.as_millis(),
        tally.violations,
    );
    row(
        "STO-12.8",
        checks,
        act_failure(&tally.act_failures),
        measured,
    )
}

/// The verdict of STO-12.11: no feed write failed by competition, every index held every act
/// within 5 seconds, the 95th percentile of an act under 500 ms, at most 20 feed writes and 20
/// chain writes of a server in a second, every act done.
pub(crate) fn verdict_of_acts(tally: &ActsTally) -> Row {
    let p95 = percentile(&tally.act_times, 950);
    let latest = tally
        .index_times
        .iter()
        .flatten()
        .max()
        .copied()
        .unwrap_or_default();
    let measured = format!(
        "STO-12.11 measured: {} acts, p95 {} ms, most feed writes in a second {}, most chain \
         writes in a second {}, latest index {} ms",
        count_of(&tally.act_times),
        p95.as_millis(),
        tally.most_feed_writes,
        tally.most_chain_writes,
        latest.as_millis(),
    );
    row(
        "STO-12.11",
        acts_checks(tally, p95),
        act_failure(&tally.act_failures),
        measured,
    )
}

/// The checks of STO-12.11 on `tally`, whose acts have the 95th percentile `p95`.
fn acts_checks(tally: &ActsTally, p95: Duration) -> Vec<(bool, String)> {
    let late = tally
        .index_times
        .iter()
        .filter(|time| time.is_none_or(|time| time > INDEX_BOUND))
        .count();
    let competition = tally.feed_failures + tally.identity_changes;
    vec![
        (
            competition > 0,
            format!(
                "no feed write fails by competition: {} failed, {} identity changed",
                tally.feed_failures, tally.identity_changes
            ),
        ),
        (
            late > 0 || tally.index_times.is_empty(),
            format!("every index the same within 5 seconds: {late} acts later or missing"),
        ),
        (
            p95 >= ACT_BOUND,
            format!(
                "an act under 500 ms at the 95th percentile: {} ms",
                p95.as_millis()
            ),
        ),
        (
            tally.most_feed_writes > MOST_WRITES_A_SECOND,
            format!(
                "at most 20 feed objects per second and server: {}",
                tally.most_feed_writes
            ),
        ),
        (
            tally.most_chain_writes > MOST_WRITES_A_SECOND,
            format!(
                "at most 20 chain objects per second and server: {}",
                tally.most_chain_writes
            ),
        ),
    ]
}

/// The checks of STO-5.13 that `server`, number `number` from 1, did not meet.
fn idle_checks(number: usize, server: &IdleServer) -> Vec<(bool, String)> {
    let requests = &server.requests;
    let most_reads = (SERVERS_ALIVE + 2) * server.rounds + 2 * server.steps_found;
    let most_writes = WRITES_A_MINUTE * server.minutes;
    let writes = requests.creates + requests.deletes;
    vec![
        (
            server.rounds == 0,
            format!("server {number} a round in the hour: none"),
        ),
        (
            requests.reads > most_reads,
            format!(
                "server {number} at most {most_reads} reads for {} rounds and {} steps found: {}",
                server.rounds, server.steps_found, requests.reads
            ),
        ),
        (
            writes > most_writes,
            format!(
                "server {number} at most {most_writes} writes in {} minutes: {writes}",
                server.minutes
            ),
        ),
        (
            requests.lists > 0,
            format!("server {number} no list: {}", requests.lists),
        ),
    ]
}

/// The verdict of STO-12.13: for each server, reads at most (N + 2) × rounds plus twice the
/// feed steps its rounds found, with N = 3, since reading ahead may read past the end of a
/// feed; writes at most 3 per started minute, no list (STO-5.13).
pub(crate) fn verdict_of_idle(servers: &[IdleServer]) -> Row {
    let mut checks = Vec::new();
    let mut parts = Vec::new();
    for (index, server) in servers.iter().enumerate() {
        checks.extend(idle_checks(index + 1, server));
        let requests = &server.requests;
        parts.push(format!(
            "{} rounds, {} steps found, {} reads, {} writes, {} lists",
            server.rounds,
            server.steps_found,
            requests.reads,
            requests.creates + requests.deletes,
            requests.lists
        ));
    }
    let none = servers
        .is_empty()
        .then(|| "a server measured: none".to_owned());
    let measured = format!("STO-12.13 measured: per server {}", parts.join("; "));
    row("STO-12.13", checks, none, measured)
}
