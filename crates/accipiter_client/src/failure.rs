//! How a call to Accipiter fails.

use ceyx_contracts::error::{ErrorClass, Failure, RetryAfterSeconds};
use ceyx_contracts::generated::ErrorUpstream;

/// An error Accipiter answered, kept whole: its code, class, request identifier, `location` and
/// `diagnostics` are never renamed or grouped (CON-13.5, ERR-3.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NeighborError {
    /// The class Ceyx adds (ERR-3.4, ERR-3.5).
    pub class: ErrorClass,
    /// The error of Accipiter, unchanged.
    pub upstream: ErrorUpstream,
    /// Its message: the fixed English text of its code, which holds no data (Accipiter ERR-2.2).
    pub message: String,
    /// The wait Accipiter stated, if any (CON-13.11).
    pub retry_after: Option<RetryAfterSeconds>,
    /// Whether the query itself is a defect of Ceyx, which its caller counts (ERR-3.2).
    pub defective_query: bool,
}

/// Why a call gave no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallFailure {
    /// Accipiter answered an error.
    Neighbor(Box<NeighborError>),
    /// The call itself failed, with a code of Ceyx: Accipiter could not be reached or stopped
    /// answering, a time limit passed (PRF-4.1), or a brake of SGN-5.7 kept the call from leaving.
    Call(Failure),
}

impl CallFailure {
    /// The class of the failure for the interface (CON-13.3).
    #[must_use]
    pub fn class(&self) -> ErrorClass {
        match self {
            Self::Neighbor(error) => error.class,
            Self::Call(failure) => failure.class(),
        }
    }
}
