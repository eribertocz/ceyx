//! The times a session lives (SGN-2.10, SGN-4.3, SGN-4.9): its idle time and its longest life,
//! as the configuration gives them.

use std::time::Duration;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::generated::SessionsSessionKind;
use ceyx_storage::session::idle_end;

use super::record::SessionRecord;

/// The times a session lives, read from the configuration by the composition root (SGN-2.10,
/// CFG-3.10, CFG-3.11, CFG-3.14).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionLimits {
    /// The idle time of a `person` session, `session.idle` (SGN-4.3, SGN-4.8).
    pub idle: Duration,
    /// The longest life of a `person` session, `session.longest` (SGN-4.3).
    pub longest: Duration,
    /// The longest life of a `screen` session, `session.wall_display_longest` (SGN-4.9), absent
    /// while the configuration has no such key: a `screen` session then counts as ended.
    pub screen_longest: Option<Duration>,
}

impl SessionLimits {
    /// Whether the session that keeps `record` ended by time at `now` (SGN-4.3): a `person`
    /// session once it has been idle for the idle time since "last used", or once it reaches
    /// its longest life; a `screen` session, which has no idle end, once it reaches its own
    /// longest life, or at once when none is known (SGN-4.9).
    #[must_use]
    pub fn ended_by_time(&self, record: &SessionRecord, now: WallTime) -> bool {
        let started = record.entry.started;
        match record.entry.kind {
            SessionsSessionKind::Person => {
                now >= idle_end(record.last_used, self.idle) || now >= after(started, self.longest)
            }
            SessionsSessionKind::Screen => self
                .screen_longest
                .is_none_or(|longest| now >= after(started, longest)),
        }
    }
}

/// The instant `duration` after `instant`.
fn after(instant: WallTime, duration: Duration) -> WallTime {
    let nanoseconds = i128::try_from(duration.as_nanos()).unwrap_or(i128::MAX);
    WallTime::from_unix_nanoseconds(instant.unix_nanoseconds().saturating_add(nanoseconds))
}
