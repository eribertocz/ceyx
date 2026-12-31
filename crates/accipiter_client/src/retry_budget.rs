//! The retries a server may make to Accipiter (PRF-5.4) and how long each waits (PRF-5.1).

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ceyx_clock_and_randomness::{MonotonicInstant, Randomness, random_bytes};
use ceyx_contracts::error::{Failure, RetryAfterSeconds};

/// The time the budget counts in (PRF-5.4).
const WINDOW: Duration = Duration::from_secs(10);

/// One retry is allowed for this many requests (PRF-5.4).
const REQUESTS_PER_RETRY: usize = 10;

/// The retries that are always allowed, so that a quiet server also retries (PRF-5.4).
const FEWEST_RETRIES: usize = 10;

/// The divisor of the random part: a `u16` over it is 0 to 50 % (PRF-5.1).
const RANDOM_DIVISOR: u64 = 131_072;

/// The requests sent in the last 10 s and the retries they allow.
#[derive(Debug, Default)]
pub(crate) struct RetryBudget(Mutex<Sent>);

/// What was sent, and what is about to be.
#[derive(Debug, Default)]
struct Sent {
    /// When each request that is no retry was sent, oldest first.
    requests: VecDeque<MonotonicInstant>,
    /// When each retry was sent, oldest first.
    retries: VecDeque<MonotonicInstant>,
    /// The retries that wait for their time.
    waiting: usize,
}

impl Sent {
    /// Whether one more retry fits beside the retries sent and `others`.
    fn has_room_beside(&self, others: usize) -> bool {
        let allowed = (self.requests.len() / REQUESTS_PER_RETRY).max(FEWEST_RETRIES);
        self.retries.len() + others < allowed
    }
}

impl RetryBudget {
    /// Counts a request, no retry, sent at `now`.
    pub(crate) fn count_request(&self, now: MonotonicInstant) {
        self.sent(now).requests.push_back(now);
    }

    /// The place of a retry decided at `now`, which is then waited for; `None` when the retries of
    /// the window and those that wait already fill the budget.
    pub(crate) fn reserve(&self, now: MonotonicInstant) -> Option<WaitingRetry<'_>> {
        let mut sent = self.sent(now);
        let fits = sent.has_room_beside(sent.waiting);
        fits.then(|| {
            sent.waiting += 1;
            WaitingRetry { budget: self }
        })
    }

    /// What was sent in the window that ends at `now`, older requests forgotten.
    fn sent(&self, now: MonotonicInstant) -> MutexGuard<'_, Sent> {
        let mut sent = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let is_old =
            |at: &MonotonicInstant| now.duration_since(*at).is_some_and(|age| age >= WINDOW);
        while sent.requests.front().is_some_and(is_old) {
            sent.requests.pop_front();
        }
        while sent.retries.front().is_some_and(is_old) {
            sent.retries.pop_front();
        }
        sent
    }
}

/// The place of a retry that waits for its time. Dropping it gives the place back.
#[derive(Debug)]
pub(crate) struct WaitingRetry<'budget> {
    /// The budget it is a place of.
    budget: &'budget RetryBudget,
}

impl WaitingRetry<'_> {
    /// Whether the retry may be sent at `now`; it is then counted. The requests that allowed it may
    /// have left the window while it waited.
    pub(crate) fn take(self, now: MonotonicInstant) -> bool {
        let mut sent = self.budget.sent(now);
        let fits = sent.has_room_beside(0);
        if fits {
            sent.retries.push_back(now);
        }
        fits
    }
}

impl Drop for WaitingRetry<'_> {
    fn drop(&mut self) {
        let mut sent = self.budget.0.lock().unwrap_or_else(PoisonError::into_inner);
        sent.waiting = sent.waiting.saturating_sub(1);
    }
}

/// How long a retry waits when Accipiter stated `stated`: that and a random 0 to 50 % of it, in
/// milliseconds rounded down (PRF-5.1).
///
/// # Errors
///
/// The failure of the randomness.
pub(crate) fn pause(
    stated: RetryAfterSeconds,
    randomness: &dyn Randomness,
) -> Result<Duration, Failure> {
    let random = u64::from(u16::from_le_bytes(random_bytes::<2>(randomness)?));
    let base = u64::from(stated.get()) * 1_000;
    Ok(Duration::from_millis(base + base * random / RANDOM_DIVISOR))
}
