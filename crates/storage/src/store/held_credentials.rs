//! The temporary set the store holds, and its renewal (STO-4.19).

use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant};
use ceyx_contracts::error::Failure;
use ceyx_http_client::HttpClient;
use tokio::sync::Mutex;

use super::failures::unavailable;
use super::instance_role::InstanceRole;
use super::temporary_set::{AttemptFailed, TemporarySet};
use super::web_identity::WebIdentity;

/// The least time between the starts of two attempts (STO-4.19).
const LEAST_BETWEEN_ATTEMPTS: Duration = Duration::from_secs(10);

/// A source of temporary sets.
pub(super) enum TemporarySource {
    /// A web identity (STO-4.20).
    WebIdentity(WebIdentity),
    /// An instance role (STO-4.21).
    InstanceRole(InstanceRole),
}

/// What the holder knows between requests.
#[derive(Default)]
struct HolderState {
    /// The set held; `None` before the first success.
    held: Option<Arc<TemporarySet>>,
    /// The start of the last attempt, on the monotonic clock.
    last_attempt: Option<MonotonicInstant>,
}

/// The set held and its renewal: one attempt at a time, at most one every 10 seconds.
pub(super) struct HeldCredentials {
    /// Where the sets come from.
    source: TemporarySource,
    /// The set held and the last attempt; its lock is held while an attempt runs, so that
    /// a request that needs a set waits for the end of the attempt (STO-4.19).
    state: Mutex<HolderState>,
}

impl HeldCredentials {
    /// A holder of no set yet, whose sets come from `source`.
    pub(super) fn new(source: TemporarySource) -> Self {
        Self {
            source,
            state: Mutex::new(HolderState::default()),
        }
    }

    /// The set to sign a request with now: after an attempt when one is due and allowed, the
    /// set held while it has not expired.
    ///
    /// # Errors
    ///
    /// `CYX_STO_UNAVAILABLE` when no unexpired set is held.
    pub(super) async fn current(
        &self,
        clock: &dyn Clock,
        http: &HttpClient,
    ) -> Result<Arc<TemporarySet>, Failure> {
        let mut state = self.state.lock().await;
        let due = state
            .held
            .as_ref()
            .is_none_or(|set| set.is_due_for_renewal(clock.wall_time()));
        let started = clock.monotonic();
        let allowed = state.last_attempt.is_none_or(|last| {
            started
                .duration_since(last)
                .is_some_and(|elapsed| elapsed >= LEAST_BETWEEN_ATTEMPTS)
        });
        if due && allowed {
            state.last_attempt = Some(started);
            if let Ok(set) = self.attempt(http).await {
                state.held = Some(Arc::new(set));
            }
        }
        state
            .held
            .as_ref()
            .filter(|set| !set.has_expired(clock.wall_time()))
            .cloned()
            .ok_or_else(unavailable)
    }

    /// One attempt at the source.
    async fn attempt(&self, http: &HttpClient) -> Result<TemporarySet, AttemptFailed> {
        match &self.source {
            TemporarySource::WebIdentity(source) => source.attempt(http).await,
            TemporarySource::InstanceRole(source) => source.attempt(http).await,
        }
    }
}
