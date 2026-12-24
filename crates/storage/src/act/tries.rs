//! An act tried again because another one took its step, though what it acts on did not change
//! (CON-17.9): each time after a random wait that doubles, until its request ends.

use std::future::Future;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant, Randomness, random_bytes, within};
use ceyx_contracts::error::Failure;

use crate::store::unavailable;

/// How long after it began an act is tried again: the default of `server.drain` (CFG-2.4), so
/// that no act outlives a server that stops. An attempt under way then goes to its end, since its
/// outcome must be known (STO-3.17).
pub const TRIED_FOR: Duration = Duration::from_secs(30);

/// The longest first wait; each later one may last twice the one before.
const FIRST_WAIT: Duration = Duration::from_millis(100);

/// The attempts of one act.
pub struct Tries<'a> {
    /// The clock of the server.
    clock: &'a dyn Clock,
    /// Its randomness, which gives the waits.
    randomness: &'a dyn Randomness,
    /// When the act began.
    began: MonotonicInstant,
    /// The longest next wait.
    longest: Duration,
}

impl<'a> Tries<'a> {
    /// The attempts of an act that begins now.
    #[must_use]
    pub fn new(clock: &'a dyn Clock, randomness: &'a dyn Randomness) -> Self {
        Self {
            clock,
            randomness,
            began: clock.monotonic(),
            longest: FIRST_WAIT,
        }
    }

    /// Waits before the next attempt, for a random time up to the longest wait, which doubles.
    ///
    /// # Errors
    ///
    /// `CYX_STO_UNAVAILABLE` once [`TRIED_FOR`] has passed: the act is not tried again. The
    /// failure of the randomness.
    pub async fn wait(&mut self) -> Result<(), Failure> {
        let left = self.left()?;
        let drawn = u32::from_be_bytes(random_bytes(self.randomness)?);
        let part = f64::from(drawn) / f64::from(u32::MAX);
        let wait = self.longest.mul_f64(part).min(left);
        self.longest = self.longest.saturating_mul(2);
        self.clock.sleep(wait).await;
        Ok(())
    }

    /// The answer of `turn`, which the act waits for no longer than it is tried.
    ///
    /// # Errors
    ///
    /// `CYX_STO_UNAVAILABLE` when [`TRIED_FOR`] passes first.
    pub async fn turn<T>(&self, turn: impl Future<Output = T> + Send) -> Result<T, Failure> {
        within(self.clock, self.left()?, turn)
            .await
            .map_err(|_| unavailable())
    }

    /// The time left.
    ///
    /// # Errors
    ///
    /// `CYX_STO_UNAVAILABLE` when there is none.
    fn left(&self) -> Result<Duration, Failure> {
        let passed = self.clock.monotonic().duration_since(self.began);
        passed
            .and_then(|passed| TRIED_FOR.checked_sub(passed))
            .filter(|left| !left.is_zero())
            .ok_or_else(unavailable)
    }
}
