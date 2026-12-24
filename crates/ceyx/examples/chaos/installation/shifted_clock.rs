//! The clock of a server whose machine tells another time (PRF-9.1).

use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant, Sleep, WallTime};

/// The nanoseconds of a millisecond.
const MILLISECOND: i128 = 1_000_000;

/// How far ahead of the right time a wall clock is, in milliseconds; behind when negative.
#[derive(Clone, Debug, Default)]
pub(crate) struct Shift(Arc<AtomicI64>);

impl Shift {
    /// Moves the clock to `milliseconds` ahead of the right time.
    pub(crate) fn set(&self, milliseconds: i64) {
        self.0.store(milliseconds, Ordering::SeqCst);
    }

    /// The line that asks a server to move its clock to `milliseconds` ahead.
    pub(crate) fn line(milliseconds: i64) -> String {
        format!("clock {milliseconds}\n")
    }

    /// Moves the clock as `line` asks; another line changes nothing.
    pub(crate) fn follow(&self, line: &str) {
        if let Some(milliseconds) = line
            .strip_prefix("clock ")
            .and_then(|written| written.trim().parse().ok())
        {
            self.set(milliseconds);
        }
    }
}

/// A clock whose wall time is ahead of another's by a [`Shift`]. Its monotonic time is the
/// other's: moving the wall clock of a machine does not move it.
pub(crate) struct ShiftedClock<Inner> {
    /// The other clock.
    inner: Inner,
    /// How far ahead the wall time is.
    shift: Shift,
}

impl<Inner: Clock> ShiftedClock<Inner> {
    /// `inner`, ahead by `shift`.
    pub(crate) const fn new(inner: Inner, shift: Shift) -> Self {
        Self { inner, shift }
    }
}

impl<Inner: Clock> Clock for ShiftedClock<Inner> {
    fn wall_time(&self) -> WallTime {
        let ahead = i128::from(self.shift.0.load(Ordering::SeqCst)) * MILLISECOND;
        WallTime::from_unix_nanoseconds(self.inner.wall_time().unix_nanoseconds() + ahead)
    }

    fn monotonic(&self) -> MonotonicInstant {
        self.inner.monotonic()
    }

    fn sleep(&self, duration: Duration) -> Sleep {
        self.inner.sleep(duration)
    }
}
