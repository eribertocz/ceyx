//! When the test indexes of servers hold the steps of acts (STO-12.8, STO-12.11).

use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant, Period, every};

use crate::act::ActAnswer;
use crate::feed_server::FeedServer;

/// The time between two looks at the indexes.
const LOOK_PERIOD: Duration = Duration::from_millis(100);

/// The time from the answer of `act` to the end of the first round of `server` whose index held
/// its step; zero when that round ended before the answer; `None` when no round did.
pub(crate) fn latency(server: &FeedServer, act: &ActAnswer) -> Option<Duration> {
    let held = server.follow.index.held_at(&act.place)?;
    Some(held.duration_since(act.answered).unwrap_or_default())
}

/// Whether every one of `servers` holds the step of every one of `acts`.
fn all_held(servers: &[&FeedServer], acts: &[ActAnswer]) -> bool {
    acts.iter()
        .all(|act| servers.iter().all(|server| latency(server, act).is_some()))
}

/// Waits until every one of `servers` holds the step of every one of `acts`, or until `limit`
/// after `last`, looking every 100 ms on `clock`.
pub(crate) async fn wait_held(
    servers: &[&FeedServer],
    acts: &[ActAnswer],
    last: MonotonicInstant,
    limit: Duration,
    clock: &dyn Clock,
) {
    let Some(period) = Period::new(LOOK_PERIOD) else {
        return;
    };
    let mut grid = every(clock, period);
    while !all_held(servers, acts) {
        let waited = clock.monotonic().duration_since(last).unwrap_or_default();
        if waited > limit {
            return;
        }
        grid.tick().await;
    }
}
