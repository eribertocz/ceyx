//! The tokens a renewal keeps (SGN-5.3, STO-7.2).

use std::time::Duration;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::error::Failure;
use ceyx_index::session::whole_milliseconds;

use crate::accipiter_token::TokenAcceptance;
use crate::attempt::TokenAnswer;
use crate::session::SessionTokens;

/// The tokens of the next generation after `previous`, from the answer `answer` of a renewal
/// at `now`: its access token, its refresh token or, when it gave none, the one kept (RFC 6749
/// section 6), and the expiry of its `expires_in`, in whole milliseconds.
///
/// # Errors
///
/// [`Failure::internal`] after the last generation (STO-7.2).
pub(super) fn renewed_tokens(
    previous: &SessionTokens,
    answer: TokenAnswer,
    now: WallTime,
) -> Result<SessionTokens, Failure> {
    let access_expires = answer
        .expires_in
        .and_then(|seconds| u64::try_from(seconds).ok())
        .and_then(|seconds| now + Duration::from_secs(seconds))
        .map(whole_milliseconds);
    Ok(SessionTokens {
        access_token: answer.access_token,
        refresh_token: answer
            .refresh_token
            .or_else(|| previous.refresh_token.clone()),
        access_expires,
        generation: previous.generation.next().ok_or_else(Failure::internal)?,
        acceptance: TokenAcceptance::Unknown,
    })
}
