//! Why a result is not delivered.

use ceyx_accipiter_client::CallFailure;
use ceyx_arrow::StreamRefusal;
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
    /// One part of the result needs more memory than a request may use (PRF-3.2).
    TooLarge,
    /// The receipt of a stream could not be read: the call failed, and the check says nothing of
    /// the receipt.
    NotRead(CallFailure),
}

impl ReceiptRefusal {
    /// The failure of Ceyx it is: `CYX_RCT_INVALID`, `CYX_RCT_KEYS_UNAVAILABLE` or
    /// `CYX_ADM_CALL_TOO_LARGE`; `None` when it is the failure of a call.
    #[must_use]
    pub const fn failure(&self) -> Option<Failure> {
        match self {
            Self::Invalid => Some(Failure::new(ErrorCode::RCT_INVALID)),
            Self::KeysUnavailable { retry_after } => Some(Failure::retry_after(
                RetryAfterErrorCode::RCT_KEYS_UNAVAILABLE,
                *retry_after,
            )),
            Self::TooLarge => Some(Failure::new(ErrorCode::ADM_CALL_TOO_LARGE)),
            Self::NotRead(_) => None,
        }
    }
}

impl From<StreamRefusal> for ReceiptRefusal {
    fn from(refusal: StreamRefusal) -> Self {
        match refusal {
            StreamRefusal::MessageTooLarge => Self::TooLarge,
            StreamRefusal::NotArrow | StreamRefusal::ColumnType | StreamRefusal::EndMissing => {
                Self::Invalid
            }
        }
    }
}
