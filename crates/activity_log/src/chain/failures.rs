//! The failures of the chain writer.

use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterErrorCode, RetryAfterSeconds};

/// The wait of `CYX_ACT_UNAVAILABLE`, in seconds (CON-15.4).
const UNAVAILABLE_WAIT: u32 = 5;

/// `CYX_ACT_UNAVAILABLE`: the records of the acts cannot be written; the acts are not done
/// (CON-15.4).
pub(super) fn act_unavailable() -> Failure {
    RetryAfterSeconds::new(UNAVAILABLE_WAIT).map_or_else(Failure::internal, |wait| {
        Failure::retry_after(RetryAfterErrorCode::ACT_UNAVAILABLE, wait)
    })
}

/// `CYX_STO_CORRUPT`: a step of the chain is damaged (CON-41.1).
pub(super) fn corrupt() -> Failure {
    Failure::new(ErrorCode::STO_CORRUPT)
}

/// Whether `failure` is `CYX_STO_CORRUPT`.
pub(super) fn is_corrupt(failure: &Failure) -> bool {
    failure.code_text() == ErrorCode::STO_CORRUPT.as_str()
}
