//! Why a result is not delivered.

use ceyx_accipiter_client::CallFailure;
use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterErrorCode, RetryAfterSeconds};

/// Why a check gives no verified receipt. There is no "probably valid".
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReceiptRefusal {
    /// The signature, the key, the fingerprint, the request, the session or the end of the stream
    /// does not hold (RCT-2.5).
    Invalid,
    /// The keys cannot be fetched and no kept key verifies the receipt (RCT-2.2).
    KeysUnavailable {
        /// The wait before trying again.
        retry_after: RetryAfterSeconds,
    },
    /// The receipt of a stream could not be read: the call failed, and the check says nothing of
    /// the receipt.
    NotRead(CallFailure),
}

impl ReceiptRefusal {
    /// The failure of Ceyx it is: `CYX_RCT_INVALID` or `CYX_RCT_KEYS_UNAVAILABLE`; `None` when it
    /// is the failure of a call.
    #[must_use]
    pub const fn failure(&self) -> Option<Failure> {
        match self {
            Self::Invalid => Some(Failure::new(ErrorCode::RCT_INVALID)),
            Self::KeysUnavailable { retry_after } => Some(Failure::retry_after(
                RetryAfterErrorCode::RCT_KEYS_UNAVAILABLE,
                *retry_after,
            )),
            Self::NotRead(_) => None,
        }
    }
}
