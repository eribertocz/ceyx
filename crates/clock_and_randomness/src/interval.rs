//! Waiting at a regular period on any clock (ENG-4.2).

use std::time::Duration;

use crate::clock::Clock;
use crate::instant::MonotonicInstant;

/// The period of an [`Interval`]: a duration that is not zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Period(Duration);

impl Period {
    /// The period of `duration`, or `None` for zero.
    #[must_use]
    pub fn new(duration: Duration) -> Option<Self> {
        if duration.is_zero() {
            None
        } else {
            Some(Self(duration))
        }
    }
}

/// Ticks on the grid `start + n × period` (n ≥ 1) of a clock's monotonic time, made by
/// [`every`].
pub struct Interval<'clock> {
    /// The clock the ticks are counted on.
    clock: &'clock dyn Clock,
    /// The instant the interval was made.
    start: MonotonicInstant,
    /// The time between two grid points.
    period: Period,
    /// The number n of the grid point of the next tick.
    next_point: u128,
}

/// The ticks of `period` on `clock`, counted from now.
#[must_use]
pub fn every(clock: &dyn Clock, period: Period) -> Interval<'_> {
    Interval {
        clock,
        start: clock.monotonic(),
        period,
        next_point: 1,
    }
}

impl Interval<'_> {
    /// Waits for the next tick. A late tick is ready at once and is not made up: the next tick
    /// is the first grid point strictly after the instant this one completed. A grid point that
    /// does not fit in a [`MonotonicInstant`] is never reached: the tick stays pending.
    pub async fn tick(&mut self) {
        let Some(deadline) = self.grid_point(self.next_point) else {
            return std::future::pending().await;
        };
        if let Some(remaining) = deadline.duration_since(self.clock.monotonic())
            && !remaining.is_zero()
        {
            self.clock.sleep(remaining).await;
        }
        let completed = self.clock.monotonic();
        self.next_point = match completed.duration_since(self.start) {
            Some(elapsed) => (elapsed.as_nanos() / self.period.0.as_nanos())
                .saturating_add(1)
                .max(self.next_point.saturating_add(1)),
            None => self.next_point.saturating_add(1),
        };
    }

    /// The instant `start + point × period`, or `None` when it does not fit.
    fn grid_point(&self, point: u128) -> Option<MonotonicInstant> {
        let nanoseconds = self.period.0.as_nanos().checked_mul(point)?;
        let seconds = u64::try_from(nanoseconds / 1_000_000_000).ok()?;
        let subsecond = u32::try_from(nanoseconds % 1_000_000_000).ok()?;
        self.start.checked_add(Duration::new(seconds, subsecond))
    }
}
