//! The limits of starting a sign-in (SGN-3.19): starts per client address in a sliding minute,
//! and attempts pending on this server.

use std::collections::{BTreeMap, VecDeque};
use std::net::IpAddr;
use std::time::Duration;

use ceyx_clock_and_randomness::MonotonicInstant;
use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};

/// The window the starts of one address are counted in: one minute (SGN-3.19).
const WINDOW: Duration = Duration::from_mins(1);

/// The attempts pending on one server: started, not yet answered here, not expired.
type Pending = BTreeMap<[u8; 32], MonotonicInstant>;

/// The counts of the limits of SGN-3.19 on one server. Its caller gives it the share of each
/// limit this server takes.
#[derive(Debug)]
pub struct StartLimits {
    /// The most starts from one client address in a minute [Default: 20].
    starts_per_address: usize,
    /// The most attempts pending [Default: 10 000].
    most_pending: usize,
    /// The instants of the starts of each address in the last minute, oldest first.
    starts: BTreeMap<IpAddr, VecDeque<MonotonicInstant>>,
    /// The expiry of each pending attempt, by the SHA-256 of its `state`.
    pending: Pending,
}

impl StartLimits {
    /// The limits of `starts_per_address` starts per client address in a minute and
    /// `most_pending` pending attempts.
    #[must_use]
    pub fn new(starts_per_address: usize, most_pending: usize) -> Self {
        Self {
            starts_per_address,
            most_pending,
            starts: BTreeMap::new(),
            pending: BTreeMap::new(),
        }
    }

    /// Admits at `now` a start from `address` whose attempt, named by `state_digest`, expires
    /// at `expires`; counts it in both limits.
    ///
    /// # Errors
    ///
    /// `CYX_SIGN_TOO_MANY_ATTEMPTS` when `address` started as many in the last minute, its
    /// wait the whole seconds until the oldest of them is a minute old; or when as many
    /// attempts are pending, its wait the whole seconds until the first of them expires. Each
    /// wait is at least 1 second. Nothing is counted then.
    pub(super) fn admit(
        &mut self,
        address: IpAddr,
        state_digest: [u8; 32],
        now: MonotonicInstant,
        expires: MonotonicInstant,
    ) -> Result<(), Failure> {
        self.forget_before(now);
        let starts = self.starts.entry(address).or_default();
        if starts.len() >= self.starts_per_address {
            let oldest = starts.front().copied().unwrap_or(now);
            let age = now.duration_since(oldest).unwrap_or_default();
            return Err(too_many(WINDOW.saturating_sub(age)));
        }
        if self.pending.len() >= self.most_pending {
            let first = self
                .pending
                .values()
                .filter_map(|expires| expires.duration_since(now))
                .min();
            return Err(too_many(first.unwrap_or_default()));
        }
        starts.push_back(now);
        self.pending.insert(state_digest, expires);
        Ok(())
    }

    /// Forgets the pending attempt named by `state_digest`: answered here, or never stored.
    pub(super) fn settle(&mut self, state_digest: &[u8; 32]) {
        self.pending.remove(state_digest);
    }

    /// Forgets the starts older than a minute and the attempts expired at `now`.
    fn forget_before(&mut self, now: MonotonicInstant) {
        self.starts.retain(|_, starts| {
            while starts
                .front()
                .is_some_and(|start| now.duration_since(*start).unwrap_or_default() >= WINDOW)
            {
                starts.pop_front();
            }
            !starts.is_empty()
        });
        self.pending.retain(|_, expires| {
            expires
                .duration_since(now)
                .is_some_and(|left| !left.is_zero())
        });
    }
}

/// `CYX_SIGN_TOO_MANY_ATTEMPTS` with the wait `wait`, rounded up to whole seconds and at
/// least 1.
fn too_many(wait: Duration) -> Failure {
    let seconds = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
    let seconds = u32::try_from(seconds.max(1)).unwrap_or(u32::MAX);
    match RetryAfterSeconds::new(seconds) {
        Some(wait) => Failure::retry_after(RetryAfterErrorCode::SIGN_TOO_MANY_ATTEMPTS, wait),
        None => Failure::internal(),
    }
}
