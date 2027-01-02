//! What keeps a call from leaving (SGN-5.7): too many tokens that Accipiter refused, or Accipiter
//! itself, which asked for silence.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ceyx_clock_and_randomness::MonotonicInstant;
use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::generated::ErrorUpstreamClass;

use crate::caller::{BrakeShare, Caller, TokenStanding};
use crate::failure::NeighborError;
use crate::problem::{TOO_MANY_FAILURES, UNSTATED_WAIT};

/// The time the refused tokens are counted in (SGN-5.7).
const WINDOW: Duration = Duration::from_mins(1);

/// The brake of one server towards Accipiter.
#[derive(Debug, Default)]
pub(crate) struct Brake(Mutex<State>);

/// What the brake knows.
#[derive(Debug, Default)]
struct State {
    /// When each token refused in the last [`WINDOW`] was refused, oldest first.
    refused: VecDeque<MonotonicInstant>,
    /// Until when Accipiter is sent nothing.
    silent_until: Option<MonotonicInstant>,
}

impl Brake {
    /// Whether a call for `caller`, `None` for one without a token, may leave at `now`.
    ///
    /// # Errors
    ///
    /// `CYX_SIGN_ACCIPITER_BRAKED` while Accipiter asked for silence, whoever calls;
    /// `CYX_SIGN_TOO_MANY_FAILURES` for a token not yet accepted while the refused ones of the
    /// window are the share of this server. Each says how long is left.
    pub(crate) fn admit(
        &self,
        caller: Option<&Caller>,
        now: MonotonicInstant,
    ) -> Result<(), Failure> {
        self.admit_silence(now)?;
        match caller {
            Some(caller) if caller.standing == TokenStanding::NotYetAccepted => {
                self.admit_new(caller.brake, now)
            }
            _ => Ok(()),
        }
    }

    /// Whether Accipiter may be called at `now` at all.
    ///
    /// # Errors
    ///
    /// `CYX_SIGN_ACCIPITER_BRAKED` while it asked for silence.
    fn admit_silence(&self, now: MonotonicInstant) -> Result<(), Failure> {
        let state = self.state(now);
        let silence = state
            .silent_until
            .and_then(|until| until.duration_since(now))
            .filter(|left| !left.is_zero());
        silence.map_or(Ok(()), |left| {
            Err(refusal(RetryAfterErrorCode::SIGN_ACCIPITER_BRAKED, left))
        })
    }

    /// Whether a token not yet accepted may leave at `now`, `share` being that of this server.
    ///
    /// # Errors
    ///
    /// Those of [`Brake::admit`].
    pub(crate) fn admit_new(
        &self,
        share: BrakeShare,
        now: MonotonicInstant,
    ) -> Result<(), Failure> {
        self.admit_silence(now)?;
        let state = self.state(now);
        let share = usize::try_from(share.0.get()).unwrap_or(usize::MAX);
        // Once this one leaves the window, fewer than the share are in it.
        let decisive = state
            .refused
            .len()
            .checked_sub(share)
            .and_then(|index| state.refused.get(index));
        match decisive {
            None => Ok(()),
            Some(at) => {
                let age = now.duration_since(*at).unwrap_or_default();
                let left = WINDOW.saturating_sub(age);
                Err(refusal(RetryAfterErrorCode::SIGN_TOO_MANY_FAILURES, left))
            }
        }
    }

    /// Learns from `error`, which Accipiter answered at `now`.
    pub(crate) fn heard(&self, error: &NeighborError, now: MonotonicInstant) {
        let mut state = self.state(now);
        if error.upstream.code == TOO_MANY_FAILURES {
            let wait = error.retry_after.unwrap_or(UNSTATED_WAIT);
            let until = now.checked_add(Duration::from_secs(u64::from(wait.get())));
            let is_longer = |until: &MonotonicInstant| {
                let known = state.silent_until;
                known.is_none_or(|known| known.duration_since(*until).is_none())
            };
            if let Some(until) = until.filter(is_longer) {
                state.silent_until = Some(until);
            }
        } else if error.upstream.class == ErrorUpstreamClass::Unauthenticated {
            state.refused.push_back(now);
        }
    }

    /// The state at `now`, the tokens refused before the window forgotten.
    fn state(&self, now: MonotonicInstant) -> MutexGuard<'_, State> {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let is_old =
            |at: &MonotonicInstant| now.duration_since(*at).is_some_and(|age| age >= WINDOW);
        while state.refused.front().is_some_and(is_old) {
            state.refused.pop_front();
        }
        state
    }
}

/// The failure of `code`, with the whole seconds, rounded up, of the time `left`.
fn refusal(code: RetryAfterErrorCode, left: Duration) -> Failure {
    let seconds = left.as_secs() + u64::from(left.subsec_nanos() > 0);
    let seconds = u32::try_from(seconds).unwrap_or(u32::MAX);
    Failure::retry_after(code, RetryAfterSeconds::at_least_one(seconds))
}
