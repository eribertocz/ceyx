//! The real clock: the only reads of the system time and the only `tokio` timers (ENG-4.2).

use std::time::{Duration, SystemTime};

use crate::clock::{Clock, Sleep};
use crate::instant::{MonotonicInstant, WallTime};

/// The clock of the system: wall time from the system time, monotonic time and waiting from
/// `tokio`'s timers. Its waits need a `tokio` runtime with timers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn wall_time(&self) -> WallTime {
        let nanoseconds = match SystemTime::now().duration_since(SystemTime::UNIX_EPOCH) {
            Ok(after) => signed_nanoseconds(after),
            Err(before) => -signed_nanoseconds(before.duration()),
        };
        WallTime::from_unix_nanoseconds(nanoseconds)
    }

    fn monotonic(&self) -> MonotonicInstant {
        MonotonicInstant::from_system(tokio::time::Instant::now())
    }

    fn sleep(&self, duration: Duration) -> Sleep {
        Sleep::new(tokio::time::sleep(duration))
    }
}

/// The nanoseconds of `duration`; every `Duration` fits in an `i128`, so the fallback is never
/// taken.
fn signed_nanoseconds(duration: Duration) -> i128 {
    i128::try_from(duration.as_nanos()).unwrap_or(i128::MAX)
}
