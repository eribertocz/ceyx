//! When a session ends by time, and when its warning `session_ending` is due (SGN-4.7,
//! CON-14.8, SGN-2.10).

use std::time::Duration;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::SafeInteger;
use ceyx_contracts::generated::{EventDetail, EventDetailEnd};
use ceyx_storage::session::idle_end;

/// The nanoseconds of one second.
const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;

/// The most seconds `seconds_left` holds (`ceyx.event`).
const MOST_SECONDS_LEFT: i128 = 86_400;

/// The times of SGN-2.10 the composition root reads from `session.idle`, `session.longest`,
/// `session.warn_idle` and `session.warn_longest`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionLifetimes {
    /// The idle time.
    pub idle: Duration,
    /// The longest life.
    pub longest: Duration,
    /// The warning before an idle end.
    pub warn_idle: Duration,
    /// The warning before the longest life.
    pub warn_longest: Duration,
}

/// What the session record says of a session's time (SGN-4.2): when it started and when it was
/// last used, as recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionTimes {
    /// When it started.
    pub started: WallTime,
    /// When it was last used, as recorded (STO-7.1).
    pub last_used: WallTime,
}

/// The end of a session by time: which one, and when.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionEnd {
    /// The idle end or the longest life.
    pub end: EventDetailEnd,
    /// When it comes.
    pub at: WallTime,
}

impl SessionLifetimes {
    /// The end of the session of `times` that comes first: its idle end, the recorded "last
    /// used" plus the idle time (STO-7.1), or its longest life, when it started plus the longest
    /// life. The idle end when both come at once.
    #[must_use]
    pub fn first_end(&self, times: SessionTimes) -> SessionEnd {
        let idle = idle_end(times.last_used, self.idle);
        let longest = later(times.started, self.longest);
        if longest.unix_nanoseconds() < idle.unix_nanoseconds() {
            SessionEnd {
                end: EventDetailEnd::Longest,
                at: longest,
            }
        } else {
            SessionEnd {
                end: EventDetailEnd::Idle,
                at: idle,
            }
        }
    }

    /// When the warning before `end` is due: the time of SGN-2.10 before it (SGN-4.7).
    #[must_use]
    pub fn warning(&self, end: SessionEnd) -> WallTime {
        let lead = match end.end {
            EventDetailEnd::Idle => self.warn_idle,
            EventDetailEnd::Longest => self.warn_longest,
        };
        WallTime::from_unix_nanoseconds(end.at.unix_nanoseconds().saturating_sub(nanoseconds(lead)))
    }
}

/// The detail of `session_ending` for `end` at `now` (CON-14.5): the whole seconds left,
/// rounded down and held between 0 and 86 400, and the end. `None` only if an integer could not
/// hold them, which that range excludes.
#[must_use]
pub fn ending_detail(end: SessionEnd, now: WallTime) -> Option<EventDetail> {
    let left = (end.at.unix_nanoseconds() - now.unix_nanoseconds())
        .div_euclid(NANOSECONDS_PER_SECOND)
        .clamp(0, MOST_SECONDS_LEFT);
    Some(EventDetail {
        end: end.end,
        seconds_left: SafeInteger::new(i64::try_from(left).ok()?)?,
    })
}

/// The time from `now` until `instant`, zero when it has come.
#[must_use]
pub fn until(now: WallTime, instant: WallTime) -> Duration {
    let left = instant.unix_nanoseconds() - now.unix_nanoseconds();
    if left <= 0 {
        return Duration::ZERO;
    }
    Duration::from_nanos(u64::try_from(left).unwrap_or(u64::MAX))
}

/// Whether `instant` has come at `now`.
#[must_use]
pub const fn has_come(now: WallTime, instant: WallTime) -> bool {
    now.unix_nanoseconds() >= instant.unix_nanoseconds()
}

/// `duration` after `instant`.
fn later(instant: WallTime, duration: Duration) -> WallTime {
    WallTime::from_unix_nanoseconds(
        instant
            .unix_nanoseconds()
            .saturating_add(nanoseconds(duration)),
    )
}

/// The nanoseconds of `duration`, held at the largest when it does not fit.
fn nanoseconds(duration: Duration) -> i128 {
    i128::try_from(duration.as_nanos()).unwrap_or(i128::MAX)
}
