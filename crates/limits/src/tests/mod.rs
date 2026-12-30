//! The tests of the limits of requests (ADM-5.1 to ADM-5.7), of the servers alive (STO-7.5), of the
//! maximums of a server and of the queue of each person (PRF-6).

use std::num::NonZeroU32;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, ManualClock, MonotonicInstant, WallTime};
use ceyx_contracts::error::{ErrorClass, Failure};

mod alive;
mod person_queue;
mod requests;
mod server_load;
mod share;

/// The instant `milliseconds` after the start of a manual clock.
fn at(milliseconds: u64) -> MonotonicInstant {
    let start = ManualClock::new(WallTime::from_unix_nanoseconds(0)).monotonic();
    start
        .checked_add(Duration::from_millis(milliseconds))
        .unwrap()
}

/// `count` servers alive.
fn servers(count: u32) -> NonZeroU32 {
    NonZeroU32::new(count).unwrap()
}

/// The seconds to wait of `failure`, which must be `CYX_ADM_TOO_MANY_REQUESTS`.
fn wait_of(failure: &Failure) -> u32 {
    assert_eq!(failure.code_text(), "CYX_ADM_TOO_MANY_REQUESTS");
    assert_eq!(failure.class(), ErrorClass::TooManyRequests);
    failure.retry_after_seconds().unwrap().get()
}
