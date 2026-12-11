//! The failures of the store, with the waits of STO-4.16.

use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterErrorCode, RetryAfterSeconds};

/// The wait of `CYX_STO_UNAVAILABLE`, in seconds.
const UNAVAILABLE_WAIT: u32 = 5;

/// The wait of the codes that stop a start, in seconds.
const START_STOP_WAIT: u32 = 60;

/// The failure of `code` with a wait of `seconds`.
fn with_wait(code: RetryAfterErrorCode, seconds: u32) -> Failure {
    RetryAfterSeconds::new(seconds)
        .map_or_else(Failure::internal, |wait| Failure::retry_after(code, wait))
}

/// `CYX_STO_UNAVAILABLE`: the store cannot be reached.
pub(crate) fn unavailable() -> Failure {
    with_wait(RetryAfterErrorCode::STO_UNAVAILABLE, UNAVAILABLE_WAIT)
}

/// `CYX_STO_CORRUPT`: a stored object is damaged, or larger than its read allows.
pub(crate) fn corrupt() -> Failure {
    Failure::new(ErrorCode::STO_CORRUPT)
}

/// `CYX_STO_NOT_SUPPORTED`: the store fails the proof.
pub(super) fn not_supported() -> Failure {
    with_wait(RetryAfterErrorCode::STO_NOT_SUPPORTED, START_STOP_WAIT)
}

/// `CYX_STO_FOLDER_IN_USE`: another server holds the lock of the folder.
pub(super) fn folder_in_use() -> Failure {
    with_wait(RetryAfterErrorCode::STO_FOLDER_IN_USE, START_STOP_WAIT)
}

/// `CYX_STO_FOLDER_UNSUPPORTED`: the folder cannot be used for storage.
pub(super) fn folder_unsupported() -> Failure {
    with_wait(RetryAfterErrorCode::STO_FOLDER_UNSUPPORTED, START_STOP_WAIT)
}

/// `CYX_STO_CLOCK_SKEW`: the clock differs from the store's by more than 5 seconds.
pub(super) fn clock_skew() -> Failure {
    with_wait(RetryAfterErrorCode::STO_CLOCK_SKEW, START_STOP_WAIT)
}
