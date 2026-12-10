//! The clock of tests: time moves only when a test moves it, and no real time passes (ENG-4.2).

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use crate::clock::{Clock, Sleep};
use crate::instant::{MonotonicInstant, WallTime};
use crate::lock::lock;

/// A waiting sleep: its deadline, then the order in which sleeps were made.
type SleepKey = (Duration, u64);

/// What a manual clock holds.
#[derive(Debug)]
struct ManualState {
    /// The wall time.
    wall_time: WallTime,
    /// The monotonic time advanced since the clock was made.
    elapsed: Duration,
    /// The number of sleeps made, which orders sleeps of the same deadline.
    sleeps_made: u64,
    /// The sleeps that wait, with the waker of their last poll.
    waiting: BTreeMap<SleepKey, Waker>,
}

/// A clock that moves only when a test calls [`ManualClock::advance`] or
/// [`ManualClock::set_wall_time`]. Its sleeps end when the clock is advanced past their
/// deadline; a test that uses it never waits.
#[derive(Clone, Debug)]
pub struct ManualClock {
    /// The state shared with the sleeps of this clock.
    state: Arc<Mutex<ManualState>>,
}

impl ManualClock {
    /// A clock whose wall time is `start` and whose monotonic time starts at zero.
    #[must_use]
    pub fn new(start: WallTime) -> Self {
        let state = ManualState {
            wall_time: start,
            elapsed: Duration::ZERO,
            sleeps_made: 0,
            waiting: BTreeMap::new(),
        };
        Self {
            state: Arc::new(Mutex::new(state)),
        }
    }

    /// Moves the wall time and the monotonic time forward by `duration` together (each stops at
    /// its largest value), then wakes, in order of their deadline, every sleep whose deadline is
    /// reached.
    pub fn advance(&self, duration: Duration) {
        let due = {
            let mut state = lock(&self.state);
            state.elapsed = state.elapsed.saturating_add(duration);
            state.wall_time =
                (state.wall_time + duration).unwrap_or(WallTime::from_unix_nanoseconds(i128::MAX));
            match state.elapsed.checked_add(Duration::from_nanos(1)) {
                Some(after) => {
                    let later = state.waiting.split_off(&(after, 0));
                    std::mem::replace(&mut state.waiting, later)
                }
                None => std::mem::take(&mut state.waiting),
            }
        };
        due.into_values().for_each(Waker::wake);
    }

    /// Sets the wall time to `wall_time`, to test a wrong clock; the monotonic time does not
    /// move.
    pub fn set_wall_time(&self, wall_time: WallTime) {
        lock(&self.state).wall_time = wall_time;
    }
}

impl Clock for ManualClock {
    fn wall_time(&self) -> WallTime {
        lock(&self.state).wall_time
    }

    fn monotonic(&self) -> MonotonicInstant {
        MonotonicInstant::from_manual(lock(&self.state).elapsed)
    }

    fn sleep(&self, duration: Duration) -> Sleep {
        let mut state = lock(&self.state);
        let order = state.sleeps_made;
        state.sleeps_made = state.sleeps_made.wrapping_add(1);
        let deadline = state.elapsed.checked_add(duration);
        Sleep::new(ManualSleep {
            state: Arc::clone(&self.state),
            key: deadline.map(|deadline| (deadline, order)),
        })
    }
}

/// A sleep of a manual clock.
struct ManualSleep {
    /// The state of its clock.
    state: Arc<Mutex<ManualState>>,
    /// Its deadline and order, or `None` when its deadline is beyond the clock: then it never
    /// ends.
    key: Option<SleepKey>,
}

impl Future for ManualSleep {
    type Output = ();

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        let Some(key) = self.key else {
            return Poll::Pending;
        };
        let mut state = lock(&self.state);
        if key.0 <= state.elapsed {
            state.waiting.remove(&key);
            Poll::Ready(())
        } else {
            state.waiting.insert(key, context.waker().clone());
            Poll::Pending
        }
    }
}

impl Drop for ManualSleep {
    fn drop(&mut self) {
        if let Some(key) = self.key {
            lock(&self.state).waiting.remove(&key);
        }
    }
}
