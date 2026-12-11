//! The retries of storage (PRF-5.4, PRF-5.5, PRF-5.7): their budget over the last 10 s and the
//! length of each pause.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ceyx_clock_and_randomness::{MonotonicInstant, Randomness, random_bytes};
use ceyx_contracts::error::Failure;

/// The window the budget counts in (PRF-5.4).
const WINDOW: Duration = Duration::from_secs(10);

/// The retries may be at most one in this many requests of the window (PRF-5.4).
const REQUESTS_PER_RETRY: usize = 10;

/// The divisor of the random part: a `u16` over it is 0 to 50 % (PRF-5.7).
const RANDOM_DIVISOR: u64 = 131_072;

/// Whether a request sent was a first request or a retry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sent {
    /// The first request of a call.
    First,
    /// A retry.
    Retry,
}

/// The requests a store sent in the last 10 s, on the monotonic clock.
#[derive(Debug, Default)]
pub(super) struct RetryBudget {
    /// Each request of the window, oldest first.
    sent: Mutex<VecDeque<(MonotonicInstant, Sent)>>,
}

impl RetryBudget {
    /// Counts a first request sent at `now`.
    pub(super) fn count_first(&self, now: MonotonicInstant) {
        let mut sent = self.window(now);
        sent.push_back((now, Sent::First));
    }

    /// Whether a retry at `now` fits: the retries of the window, plus this one, are at most a
    /// tenth of the requests of the window. When it fits, it is counted.
    pub(super) fn take_retry(&self, now: MonotonicInstant) -> bool {
        let mut sent = self.window(now);
        let retries = sent.iter().filter(|(_, kind)| *kind == Sent::Retry).count();
        let fits = (retries + 1) * REQUESTS_PER_RETRY <= sent.len();
        if fits {
            sent.push_back((now, Sent::Retry));
        }
        fits
    }

    /// The requests of the window that ends at `now`, older ones dropped.
    fn window(&self, now: MonotonicInstant) -> MutexGuard<'_, VecDeque<(MonotonicInstant, Sent)>> {
        let mut sent = self.sent.lock().unwrap_or_else(PoisonError::into_inner);
        while sent
            .front()
            .is_some_and(|(at, _)| now.duration_since(*at).is_some_and(|age| age >= WINDOW))
        {
            sent.pop_front();
        }
        sent
    }
}

/// The pause before a retry: `base` plus `base × r / 131072` milliseconds, rounded down, where
/// `r` is the `u16` in little-endian of 2 bytes of `randomness`.
///
/// # Errors
///
/// The failure of the randomness.
pub(super) fn pause(base: Duration, randomness: &dyn Randomness) -> Result<Duration, Failure> {
    let random = u64::from(u16::from_le_bytes(random_bytes::<2>(randomness)?));
    let base_milliseconds = u64::try_from(base.as_millis()).map_err(|_| Failure::internal())?;
    let extra = base_milliseconds.saturating_mul(random) / RANDOM_DIVISOR;
    Ok(Duration::from_millis(
        base_milliseconds.saturating_add(extra),
    ))
}
