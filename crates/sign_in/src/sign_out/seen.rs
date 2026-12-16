//! The logout tokens this server has seen, under the pair (`iss`, `jti`), for 10 minutes
//! (SGN-7.2, CON-45.8).

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use ceyx_clock_and_randomness::MonotonicInstant;
use ceyx_contracts::error::Failure;

/// How long a pair (`iss`, `jti`) is kept: 10 minutes (CON-45.8).
pub const SEEN_FOR: Duration = Duration::from_mins(10);

/// The pairs (`iss`, `jti`) seen, each with the monotonic instant it was first seen.
type Pairs = BTreeMap<(String, String), MonotonicInstant>;

/// The pairs (`iss`, `jti`) of the logout tokens this server received, in its memory only,
/// each with the monotonic instant it was first seen (CON-45.8). A replay received by another
/// server ends sessions that have already ended, so it changes nothing.
#[derive(Default)]
pub struct SeenLogoutTokens {
    /// The pairs, with the instant each was seen.
    seen: Mutex<Pairs>,
}

impl SeenLogoutTokens {
    /// No pair seen.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the pair (`issuer`, `jti`) is seen for the first time within 10 minutes at
    /// `now`; it is then kept from `now`. The pairs seen 10 minutes or more before `now` are
    /// dropped first, so such a pair is read again.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock is broken.
    pub fn first_sight(
        &self,
        issuer: &str,
        jti: &str,
        now: MonotonicInstant,
    ) -> Result<bool, Failure> {
        let mut seen = self.lock()?;
        seen.retain(|_, since| now.duration_since(*since).unwrap_or_default() < SEEN_FOR);
        let pair = (issuer.to_owned(), jti.to_owned());
        if seen.contains_key(&pair) {
            return Ok(false);
        }
        seen.insert(pair, now);
        Ok(true)
    }

    /// Forgets the pair (`issuer`, `jti`): its sessions could not all be ended, so the same
    /// token is read again.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock is broken.
    pub fn forget(&self, issuer: &str, jti: &str) -> Result<(), Failure> {
        self.lock()?.remove(&(issuer.to_owned(), jti.to_owned()));
        Ok(())
    }

    /// The pairs, locked.
    fn lock(&self) -> Result<MutexGuard<'_, Pairs>, Failure> {
        self.seen.lock().ok().ok_or_else(Failure::internal)
    }
}
