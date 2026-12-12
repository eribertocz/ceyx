//! The run of STO-12.11: for its length, each server starts an act every 15 ms on its own grid,
//! on 1 000 items of its own chosen in turn, each act in its own task; then every index is
//! timed and the writes of every server are counted per whole second.

use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{MonotonicInstant, Period, every};
use tokio::task::JoinSet;

use crate::act::{ActAnswer, ActFailure, ActServer, Item, act};
use crate::feed_server::FeedServer;
use crate::feed_verdict::ActsTally;
use crate::grouped::log_now;
use crate::held::{latency, wait_held};
use crate::servers::Ports;

/// The items of each server in STO-12.11.
const ITEMS: usize = 1_000;

/// The time between two acts of a server: about 66.7 per second, 200 over three servers.
const ACT_SPACING: Duration = Duration::from_millis(15);

/// How long after the last act an index may still be timed.
const TIMED_AFTER: Duration = Duration::from_mins(1);

/// What the acts of the row answered, and when the row ended.
pub(crate) struct ActsRun {
    /// The tally of the row.
    pub(crate) tally: ActsTally,
    /// The answer of the last act, or the end of the row without one.
    pub(crate) last_act: MonotonicInstant,
}

/// The acts of `server` for `length` from `start`, one every 15 ms, on `items` in turn, each in
/// its own task.
async fn run_server(
    server: Arc<ActServer>,
    items: Vec<Arc<Item>>,
    length: Duration,
) -> Vec<Result<ActAnswer, ActFailure>> {
    let clock = Arc::clone(&server.ports.clock);
    let Some(period) = Period::new(ACT_SPACING) else {
        return vec![Err("no period".to_owned())];
    };
    let start = clock.monotonic();
    let mut grid = every(&*clock, period);
    let mut acts = JoinSet::new();
    for item in items.iter().cycle() {
        if clock.monotonic().duration_since(start).unwrap_or_default() >= length {
            break;
        }
        let server = Arc::clone(&server);
        let item = Arc::clone(item);
        acts.spawn(async move { act(&server, &item).await });
        grid.tick().await;
    }
    acts.join_all().await
}

/// The most of `instants` in one whole second of `length` from `start`.
fn most_in_a_second(
    instants: &[MonotonicInstant],
    start: MonotonicInstant,
    length: Duration,
) -> u64 {
    let seconds = usize::try_from(length.as_secs()).unwrap_or(0);
    let mut counts = vec![0_u64; seconds];
    for instant in instants {
        let Some(since) = instant.duration_since(start) else {
            continue;
        };
        if let Some(count) = usize::try_from(since.as_secs())
            .ok()
            .and_then(|second| counts.get_mut(second))
        {
            *count += 1;
        }
    }
    counts.into_iter().max().unwrap_or(0)
}

/// Counts in `tally` the writes of `servers` from `start`: the feed writes that failed or took
/// a new identity, and the most feed and chain writes of a server in a whole second of
/// `length`.
fn count_writes(
    tally: &mut ActsTally,
    servers: &[FeedServer],
    start: MonotonicInstant,
    length: Duration,
) {
    let after = |instants: &[MonotonicInstant]| {
        u64::try_from(
            instants
                .iter()
                .filter(|instant| instant.duration_since(start).is_some())
                .count(),
        )
        .unwrap_or(u64::MAX)
    };
    for server in servers {
        let feed = log_now(&server.feed_log);
        let chain = log_now(&server.chain_log);
        tally.feed_failures += after(&feed.failures);
        tally.identity_changes += after(&feed.identity_changes);
        tally.most_feed_writes =
            tally
                .most_feed_writes
                .max(most_in_a_second(&feed.writes, start, length));
        tally.most_chain_writes =
            tally
                .most_chain_writes
                .max(most_in_a_second(&chain.writes, start, length));
    }
}

/// Runs STO-12.11 for `length` on `servers`.
pub(crate) async fn measure_acts(
    servers: &[FeedServer],
    ports: &Ports,
    length: Duration,
) -> ActsRun {
    let mut tally = ActsTally::default();
    let start = ports.clock.monotonic();
    let mut runs = JoinSet::new();
    for server in servers {
        let mut items = Vec::with_capacity(ITEMS);
        for _ in 0..ITEMS {
            match Item::new(ports) {
                Ok(item) => items.push(Arc::new(item)),
                Err(failure) => tally.act_failures.push(failure.code_text().to_owned()),
            }
        }
        runs.spawn(run_server(Arc::clone(&server.act), items, length));
    }
    let mut answers = Vec::new();
    for answered in runs.join_all().await.into_iter().flatten() {
        match answered {
            Ok(answer) => answers.push(answer),
            Err(failure) => tally.act_failures.push(failure),
        }
    }
    let last_act = answers
        .iter()
        .map(|answer| answer.answered)
        .reduce(|latest, answered| {
            if answered.duration_since(latest).is_some() {
                answered
            } else {
                latest
            }
        })
        .unwrap_or_else(|| ports.clock.monotonic());
    let all: Vec<&FeedServer> = servers.iter().collect();
    wait_held(&all, &answers, last_act, TIMED_AFTER, &*ports.clock).await;
    tally.act_times = answers.iter().map(|answer| answer.time).collect();
    tally.index_times = answers
        .iter()
        .map(|answer| {
            all.iter()
                .map(|server| latency(server, answer))
                .try_fold(Duration::ZERO, |latest, time| {
                    time.map(|time| latest.max(time))
                })
        })
        .collect();
    count_writes(&mut tally, servers, start, length);
    ActsRun { tally, last_act }
}
