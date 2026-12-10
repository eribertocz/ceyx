//! The two kinds of instant the port gives: wall time and monotonic time (ENG-4.2).

use std::ops::{Add, Sub};
use std::time::{Duration, SystemTime};

const NANOSECONDS_PER_MILLISECOND: i128 = 1_000_000;
const NANOSECONDS_PER_SECOND: u128 = 1_000_000_000;

/// An instant in UTC, held as whole nanoseconds since 1970-01-01T00:00:00Z.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WallTime(i128);

impl WallTime {
    /// The instant `nanoseconds` after 1970-01-01T00:00:00Z (before it when negative).
    #[must_use]
    pub const fn from_unix_nanoseconds(nanoseconds: i128) -> Self {
        Self(nanoseconds)
    }

    /// The nanoseconds since 1970-01-01T00:00:00Z.
    #[must_use]
    pub const fn unix_nanoseconds(self) -> i128 {
        self.0
    }

    /// The milliseconds since 1970-01-01T00:00:00Z, rounded toward negative infinity.
    #[must_use]
    pub const fn unix_milliseconds(self) -> i128 {
        self.0.div_euclid(NANOSECONDS_PER_MILLISECOND)
    }

    /// The instant as a `SystemTime`: the Unix epoch plus or minus the nanoseconds, or `None`
    /// when it does not fit. It is how a library that takes a `SystemTime` gets the time of the
    /// port (ENG-4.2).
    #[must_use]
    pub fn system_time(self) -> Option<SystemTime> {
        let magnitude = self.0.unsigned_abs();
        let seconds = u64::try_from(magnitude / NANOSECONDS_PER_SECOND).ok()?;
        let subsecond = u32::try_from(magnitude % NANOSECONDS_PER_SECOND).ok()?;
        let distance = Duration::new(seconds, subsecond);
        if self.0 >= 0 {
            SystemTime::UNIX_EPOCH.checked_add(distance)
        } else {
            SystemTime::UNIX_EPOCH.checked_sub(distance)
        }
    }
}

impl Add<Duration> for WallTime {
    type Output = Option<WallTime>;

    /// The instant `duration` later, or `None` when it does not fit.
    fn add(self, duration: Duration) -> Option<WallTime> {
        let nanoseconds = i128::try_from(duration.as_nanos()).ok()?;
        self.0.checked_add(nanoseconds).map(WallTime)
    }
}

impl Sub<Duration> for WallTime {
    type Output = Option<WallTime>;

    /// The instant `duration` earlier, or `None` when it does not fit.
    fn sub(self, duration: Duration) -> Option<WallTime> {
        let nanoseconds = i128::try_from(duration.as_nanos()).ok()?;
        self.0.checked_sub(nanoseconds).map(WallTime)
    }
}

/// Where a monotonic instant was read: only this crate builds one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reading {
    /// An instant of the system's monotonic clock.
    System(tokio::time::Instant),
    /// An instant of a manual clock: the time it was advanced since it was made.
    Manual(Duration),
}

/// An opaque instant of a clock that never goes back. It cannot be built from a number outside
/// this crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonotonicInstant(Reading);

impl MonotonicInstant {
    /// An instant of the system's monotonic clock.
    pub(crate) const fn from_system(instant: tokio::time::Instant) -> Self {
        Self(Reading::System(instant))
    }

    /// An instant of a manual clock, `elapsed` after it was made.
    pub(crate) const fn from_manual(elapsed: Duration) -> Self {
        Self(Reading::Manual(elapsed))
    }

    /// The time from `earlier` to this instant, or `None` when `earlier` is later (or when the
    /// two instants come from different kinds of clock).
    #[must_use]
    pub fn duration_since(self, earlier: MonotonicInstant) -> Option<Duration> {
        match (self.0, earlier.0) {
            (Reading::System(later), Reading::System(earlier)) => {
                later.checked_duration_since(earlier)
            }
            (Reading::Manual(later), Reading::Manual(earlier)) => later.checked_sub(earlier),
            _ => None,
        }
    }

    /// The instant `duration` later, or `None` when it does not fit.
    #[must_use]
    pub fn checked_add(self, duration: Duration) -> Option<MonotonicInstant> {
        match self.0 {
            Reading::System(instant) => instant.checked_add(duration).map(Self::from_system),
            Reading::Manual(elapsed) => elapsed.checked_add(duration).map(Self::from_manual),
        }
    }
}
