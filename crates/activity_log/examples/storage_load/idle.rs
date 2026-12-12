//! The run of STO-12.13: after a quiet time from the last act, one idle hour in which only
//! rounds, layout reads and signs of life run; the requests of each server are counted over the
//! rounds that started in it (STO-5.13).

use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant, Period, every};

use crate::delayed_store::Requests;
use crate::feed_server::FeedServer;
use crate::feed_verdict::IdleServer;
use crate::follow::RoundStart;

/// The time between two looks for the round after the hour.
const LOOK_PERIOD: Duration = Duration::from_millis(100);

/// How long after the hour the round that closes it may come.
const CLOSING_ROUND_WITHIN: Duration = Duration::from_secs(30);

/// The seconds of a minute.
const MINUTE: Duration = Duration::from_mins(1);

/// What `later` counted that `earlier` had not.
fn since(later: Requests, earlier: Requests) -> Requests {
    Requests {
        creates: later.creates.saturating_sub(earlier.creates),
        reads: later.reads.saturating_sub(earlier.reads),
        lists: later.lists.saturating_sub(earlier.lists),
        deletes: later.deletes.saturating_sub(earlier.deletes),
        bytes_sent: later.bytes_sent.saturating_sub(earlier.bytes_sent),
        bytes_received: later.bytes_received.saturating_sub(earlier.bytes_received),
        lost_answers: later.lost_answers.saturating_sub(earlier.lost_answers),
    }
}

/// The first of `rounds` that started at or after `instant`.
fn first_from(rounds: &[RoundStart], instant: MonotonicInstant) -> Option<(usize, RoundStart)> {
    rounds
        .iter()
        .copied()
        .enumerate()
        .find(|(_, round)| round.at.duration_since(instant).is_some())
}

/// Sleeps on `clock` until `instant`.
async fn sleep_until(clock: &dyn Clock, instant: MonotonicInstant) {
    if let Some(remaining) = instant.duration_since(clock.monotonic()) {
        clock.sleep(remaining).await;
    }
}

/// What `server` did between `start` and `end`: the rounds that started in it, and the
/// requests from the first of them to the first round after it; `None` without such rounds.
fn idle_of(
    server: &FeedServer,
    start: MonotonicInstant,
    end: MonotonicInstant,
    minutes: u64,
) -> Option<IdleServer> {
    let rounds = server.follow.rounds();
    let (first, opening) = first_from(&rounds, start)?;
    let (after, closing) = first_from(&rounds, end)?;
    Some(IdleServer {
        rounds: u64::try_from(after.checked_sub(first)?).ok()?,
        steps_found: closing.steps_found.saturating_sub(opening.steps_found),
        minutes,
        requests: since(closing.requests, opening.requests),
    })
}

/// Runs STO-12.13 on `servers`: waits `quiet` after `last_act`, then `idle`, then the round of
/// each server that closes it.
pub(crate) async fn measure_idle(
    servers: &[FeedServer],
    clock: &dyn Clock,
    last_act: MonotonicInstant,
    quiet: Duration,
    idle: Duration,
) -> Vec<IdleServer> {
    if let Some(quiet_end) = last_act.checked_add(quiet) {
        sleep_until(clock, quiet_end).await;
    }
    let start = clock.monotonic();
    let Some(end) = start.checked_add(idle) else {
        return Vec::new();
    };
    sleep_until(clock, end).await;
    let minutes = idle.as_secs().div_ceil(MINUTE.as_secs());
    if let Some(period) = Period::new(LOOK_PERIOD) {
        let mut grid = every(clock, period);
        let closed = |server: &FeedServer| first_from(&server.follow.rounds(), end).is_some();
        while !servers.iter().all(closed)
            && clock.monotonic().duration_since(end).unwrap_or_default() < CLOSING_ROUND_WITHIN
        {
            grid.tick().await;
        }
    }
    servers
        .iter()
        .map(|server| idle_of(server, start, end, minutes).unwrap_or_default())
        .collect()
}
