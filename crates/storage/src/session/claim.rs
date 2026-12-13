//! One renewal at a time: the renewal claim of a token generation (STO-7.2, SGN-5.4).

use std::time::Duration;

use ceyx_clock_and_randomness::MonotonicInstant;
use ceyx_contracts::error::Failure;

use super::names::{SessionIdentifier, TokenGeneration, claim_sequence};
use super::sealed::SealedSteps;
use crate::sequence::{NewStep, Step, WriteOutcome};

/// How long the servers that did not take a claim read the session before one of them takes
/// the claim over (STO-7.2).
pub const RENEWAL_WAIT: Duration = Duration::from_secs(30);

/// The answer of [`claim_renewal`] (STO-7.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClaimOutcome {
    /// This server created the step: it renews, and writes the session's step with the next
    /// generation.
    Renew(Step),
    /// Another server created the step: this one reads the session at every round, and takes
    /// the claim over after [`RENEWAL_WAIT`] when the next generation has not come
    /// ([`takes_over`]), by claiming again after this step.
    Watch(Step),
    /// A step of the claim does not open (STO-7.6): its session ends.
    NotOpened,
}

/// Claims the renewal of the tokens of generation `generation` of `session` (STO-7.2): creates
/// the step after `after`, the last step of the claim this server read, or step 1, in the
/// claim's sealed sequence (STO-2.3, STO-7.6). Whoever creates it renews.
///
/// # Errors
///
/// Those of [`SealedSteps::write`]; [`Failure::internal`] when the claim's name is not a
/// sequence name, which its form excludes.
pub async fn claim_renewal(
    steps: &SealedSteps<'_>,
    session: &SessionIdentifier,
    generation: TokenGeneration,
    after: Option<&Step>,
    step: NewStep,
) -> Result<ClaimOutcome, Failure> {
    let sequence = claim_sequence(session, generation)?;
    Ok(match steps.write(&sequence, after, step).await? {
        Ok(WriteOutcome::Written(written)) => ClaimOutcome::Renew(written),
        Ok(WriteOutcome::Taken(taken)) => ClaimOutcome::Watch(taken),
        Err(_) => ClaimOutcome::NotOpened,
    })
}

/// Whether a server that has watched a claim since `since`, on its own monotonic clock, takes
/// it over at `now` (STO-7.2, STO-1.8): once 30 seconds have passed and the session has not
/// come to the next generation.
#[must_use]
pub fn takes_over(since: MonotonicInstant, now: MonotonicInstant) -> bool {
    now.duration_since(since)
        .is_some_and(|watched| watched >= RENEWAL_WAIT)
}
