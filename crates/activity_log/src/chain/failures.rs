//! The failures of the chain writer.

use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_storage::store::is_read_only;

/// The wait of `CYX_ACT_UNAVAILABLE`, in seconds (CON-15.4).
const UNAVAILABLE_WAIT: u32 = 5;

/// `CYX_ACT_UNAVAILABLE`: the records of the acts cannot be written; the acts are not done
/// (CON-15.4).
pub(crate) fn act_unavailable() -> Failure {
    RetryAfterSeconds::new(UNAVAILABLE_WAIT).map_or_else(Failure::internal, |wait| {
        Failure::retry_after(RetryAfterErrorCode::ACT_UNAVAILABLE, wait)
    })
}

/// What the acts answer when the store failed a step of the chain with `failure`:
/// `CYX_STO_READ_ONLY` as it is, for the server refuses every act that writes (ADM-6.6);
/// `CYX_ACT_UNAVAILABLE` for any other (CON-15.4).
pub(crate) fn unwritten(failure: Failure) -> Failure {
    if is_read_only(&failure) {
        failure
    } else {
        act_unavailable()
    }
}

/// `CYX_STO_CORRUPT`: a step of the chain is damaged (CON-41.1).
pub(crate) fn corrupt() -> Failure {
    Failure::new(ErrorCode::STO_CORRUPT)
}

/// Whether `failure` is `CYX_STO_CORRUPT`.
pub(crate) fn is_corrupt(failure: &Failure) -> bool {
    failure.code_text() == ErrorCode::STO_CORRUPT.as_str()
}
