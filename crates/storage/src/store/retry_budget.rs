//! The retries of storage (PRF-5.4, PRF-5.5, PRF-5.7): their budget over the last 10 s and the
//! length of each pause.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ceyx_clock_and_randomness::{MonotonicInstant, Randomness, random_bytes};
use ceyx_contracts::error::Failure;

/// The window the budget counts in (PRF-5.4).
const WINDOW: Duration = Duration::from_secs(10);

/// The retries may be at most one in this many first requests of the window (PRF-5.4).
const REQUESTS_PER_RETRY: usize = 10;

/// The retries of the window that always fit, so that one person on a quiet server is served too
/// (PRF-5.4).
const ALWAYS_ALLOWED: usize = 10;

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

    /// Whether a retry at `now` fits: the retries of the window, plus this one, are at most ten, or
    /// at most a tenth of the first requests of the window. When it fits, it is counted.
    pub(super) fn take_retry(&self, now: MonotonicInstant) -> bool {
        let mut sent = self.window(now);
        let retries = sent.iter().filter(|(_, kind)| *kind == Sent::Retry).count();
        let first = sent.len() - retries;
        let fits = retries < ALWAYS_ALLOWED || (retries + 1) * REQUESTS_PER_RETRY <= first;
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

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use ceyx_clock_and_randomness::{Clock as _, ManualClock, WallTime};

    use super::RetryBudget;

    /// How many of `asked` retries fit after `requests` first requests.
    fn retried(requests: usize, asked: usize) -> usize {
        let now = ManualClock::new(WallTime::from_unix_nanoseconds(0)).monotonic();
        let budget = RetryBudget::default();
        (0..requests).for_each(|_| budget.count_first(now));
        (0..asked).filter(|_| budget.take_retry(now)).count()
    }

    #[test]
    fn prf_5_4_case_25_a_tenth_of_the_requests_is_retried_and_ten_always() {
        assert_eq!(retried(200, 100), 20);
        assert_eq!(retried(20, 10), 10);
        assert_eq!(retried(20, 11), 10);
        assert_eq!(retried(1, 1), 1);
    }

    #[test]
    fn prf_5_4_the_ten_are_of_the_last_10_seconds() {
        let clock = ManualClock::new(WallTime::from_unix_nanoseconds(0));
        let budget = RetryBudget::default();
        assert!((0..10).all(|_| budget.take_retry(clock.monotonic())));
        assert!(!budget.take_retry(clock.monotonic()));
        clock.advance(Duration::from_secs(10));
        assert!(budget.take_retry(clock.monotonic()));
    }
}
