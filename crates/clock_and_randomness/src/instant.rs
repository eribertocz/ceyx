//! The two kinds of instant the port gives: wall time and monotonic time (ENG-4.2).

use std::ops::{Add, Sub};
use std::time::{Duration, SystemTime};

const NANOSECONDS_PER_MILLISECOND: i128 = 1_000_000;
const NANOSECONDS_PER_SECOND: u128 = 1_000_000_000;
const MILLISECONDS_PER_SECOND: i128 = 1_000;
const SECONDS_PER_DAY: i128 = 86_400;
const SECONDS_PER_HOUR: i128 = 3_600;
const SECONDS_PER_MINUTE: i128 = 60;
/// The days from 0000-03-01 to 1970-01-01 in the proleptic Gregorian calendar.
const DAYS_FROM_YEAR_ZERO_MARCH: i128 = 719_468;
/// The days of 400 years of the Gregorian calendar.
const DAYS_PER_ERA: i128 = 146_097;
/// The last year an instant is written in (CON-1.12): four digits.
const LAST_WRITTEN_YEAR: i128 = 9_999;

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

    /// The instant written as Ceyx writes every instant (CON-1.12): RFC 3339 in UTC, of the form
    /// `YYYY-MM-DDTHH:MM:SS.mmmZ`, with exactly three digits of fraction, its milliseconds
    /// rounded toward the past, so the same instant always gives the same bytes. `None` outside
    /// the years 0000 to 9999.
    #[must_use]
    pub fn rfc3339(self) -> Option<String> {
        let milliseconds = self.unix_milliseconds();
        let seconds = milliseconds.div_euclid(MILLISECONDS_PER_SECOND);
        let millisecond = milliseconds.rem_euclid(MILLISECONDS_PER_SECOND);
        let second_of_day = seconds.rem_euclid(SECONDS_PER_DAY);
        let (year, month, day) = civil_date(seconds.div_euclid(SECONDS_PER_DAY));
        if !(0..=LAST_WRITTEN_YEAR).contains(&year) {
            return None;
        }
        let hour = second_of_day / SECONDS_PER_HOUR;
        let minute = second_of_day % SECONDS_PER_HOUR / SECONDS_PER_MINUTE;
        let second = second_of_day % SECONDS_PER_MINUTE;
        Some(format!(
            "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millisecond:03}Z"
        ))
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

/// The year, month and day of the proleptic Gregorian calendar of the day `days` after
/// 1970-01-01 (before it when negative), counted in eras of 400 years that start on March 1.
fn civil_date(days: i128) -> (i128, i128, i128) {
    let from_year_zero = days + DAYS_FROM_YEAR_ZERO_MARCH;
    let era = from_year_zero.div_euclid(DAYS_PER_ERA);
    let day_of_era = from_year_zero.rem_euclid(DAYS_PER_ERA);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 {
        month_from_march + 3
    } else {
        month_from_march - 9
    };
    let year = year_of_era + era * 400 + i128::from(month <= 2);
    (year, month, day)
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
