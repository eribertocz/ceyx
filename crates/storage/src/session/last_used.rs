//! When "last used" is written, and the idle end it gives (STO-7.1, SGN-4.8).

use std::time::Duration;

use ceyx_clock_and_randomness::WallTime;

/// The shortest time between two writes of "last used" for acts of the person (STO-7.1).
pub const LAST_USED_PERIOD: Duration = Duration::from_mins(5);

/// What a request on a session is, for its idle time (STO-7.1, SGN-4.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionUse {
    /// A request caused by an act of the person (SGN-4.8).
    ActOfPerson,
    /// The act that answers a warning, "Continue" (SGN-4.7).
    AnswerToWarning,
    /// Any other request: timers, reconnection, retries, automatic updates, screen mode. It
    /// is not a use (SGN-4.8, SGN-4.14).
    NotAUse,
}

/// Whether a request of kind `request` at `now` writes "last used" in a new step of the
/// session whose recorded "last used" is `recorded` (STO-7.1): the answer to a warning at
/// once; an act of the person only when 5 minutes or more have passed since `recorded`;
/// anything else never.
#[must_use]
pub fn writes_last_used(recorded: WallTime, now: WallTime, request: SessionUse) -> bool {
    match request {
        SessionUse::AnswerToWarning => true,
        SessionUse::NotAUse => false,
        SessionUse::ActOfPerson => {
            now.unix_nanoseconds() - recorded.unix_nanoseconds()
                >= i128::try_from(LAST_USED_PERIOD.as_nanos()).unwrap_or(i128::MAX)
        }
    }
}

/// The idle end of a session (STO-7.1): its recorded "last used" plus the idle time, the same
/// on every server.
#[must_use]
pub fn idle_end(recorded: WallTime, idle_time: Duration) -> WallTime {
    let idle = i128::try_from(idle_time.as_nanos()).unwrap_or(i128::MAX);
    WallTime::from_unix_nanoseconds(recorded.unix_nanoseconds().saturating_add(idle))
}
