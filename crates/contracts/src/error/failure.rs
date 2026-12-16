//! The typed error of the server (ERR-6.3).

use std::fmt;

use super::class::ErrorClass;
use super::code::{ErrorCode, RetryAfterErrorCode};

/// The seconds to wait before trying again: from 1 (CON-13.9).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RetryAfterSeconds(u32);

impl RetryAfterSeconds {
    /// The wait of `seconds`, or `None` for 0.
    ///
    /// ```
    /// use ceyx_contracts::error::RetryAfterSeconds;
    ///
    /// assert_eq!(RetryAfterSeconds::new(30).map(RetryAfterSeconds::get), Some(30));
    /// assert_eq!(RetryAfterSeconds::new(0), None);
    /// ```
    #[must_use]
    pub const fn new(seconds: u32) -> Option<Self> {
        if seconds == 0 {
            None
        } else {
            Some(Self(seconds))
        }
    }

    /// The wait of `seconds`, or of 1 second for 0: for a wait worked out by the server, which is
    /// never shorter than 1 second (CON-13.9).
    ///
    /// ```
    /// use ceyx_contracts::error::RetryAfterSeconds;
    ///
    /// assert_eq!(RetryAfterSeconds::at_least_one(30).get(), 30);
    /// assert_eq!(RetryAfterSeconds::at_least_one(0).get(), 1);
    /// ```
    #[must_use]
    pub const fn at_least_one(seconds: u32) -> Self {
        Self(if seconds == 0 { 1 } else { seconds })
    }

    /// The seconds to wait.
    ///
    /// ```
    /// use ceyx_contracts::error::RetryAfterSeconds;
    ///
    /// assert_eq!(RetryAfterSeconds::new(5).unwrap().get(), 5);
    /// ```
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// The code of a failure, with its wait when its class carries one (ERR-2.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FailureCode {
    /// A code without a wait.
    Plain(ErrorCode),
    /// A code with its wait.
    RetryAfter(RetryAfterErrorCode, RetryAfterSeconds),
}

/// A failure of the server: always a code of the registry (ERR-1.1, ERR-6.3). Its text is
/// only the fixed message of its code (ERR-1.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failure(FailureCode);

impl Failure {
    /// The failure of `code`.
    ///
    /// ```
    /// use ceyx_contracts::error::{ErrorCode, Failure};
    ///
    /// let failure = Failure::new(ErrorCode::HTTP_ROUTE_NOT_FOUND);
    /// assert_eq!(failure.code_text(), "CYX_HTTP_ROUTE_NOT_FOUND");
    /// assert_eq!(failure.retry_after_seconds(), None);
    /// ```
    #[must_use]
    pub const fn new(code: ErrorCode) -> Self {
        Self(FailureCode::Plain(code))
    }

    /// The failure of `code`, which waits `wait` before trying again (ERR-2.2).
    ///
    /// ```
    /// use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
    ///
    /// let wait = RetryAfterSeconds::new(30).unwrap();
    /// let failure = Failure::retry_after(RetryAfterErrorCode::ADM_MAINTENANCE, wait);
    /// assert_eq!(failure.code_text(), RetryAfterErrorCode::ADM_MAINTENANCE.as_str());
    /// assert_eq!(failure.retry_after_seconds(), Some(wait));
    /// ```
    #[must_use]
    pub const fn retry_after(code: RetryAfterErrorCode, wait: RetryAfterSeconds) -> Self {
        Self(FailureCode::RetryAfter(code, wait))
    }

    /// The unexpected failure, `CYX_INTERNAL` (CON-13.7).
    ///
    /// ```
    /// use ceyx_contracts::error::{ErrorClass, Failure};
    ///
    /// assert_eq!(Failure::internal().code_text(), "CYX_INTERNAL");
    /// assert_eq!(Failure::internal().class(), ErrorClass::Internal);
    /// ```
    #[must_use]
    pub const fn internal() -> Self {
        Self::new(ErrorCode::INTERNAL)
    }

    /// The code, `CYX_…`.
    ///
    /// ```
    /// use ceyx_contracts::error::{ErrorCode, Failure};
    ///
    /// assert_eq!(Failure::new(ErrorCode::INTERNAL).code_text(), "CYX_INTERNAL");
    /// ```
    #[must_use]
    pub const fn code_text(&self) -> &'static str {
        match self.0 {
            FailureCode::Plain(code) => code.as_str(),
            FailureCode::RetryAfter(code, _) => code.as_str(),
        }
    }

    /// The class of the code.
    ///
    /// ```
    /// use ceyx_contracts::error::{ErrorClass, ErrorCode, Failure};
    ///
    /// assert_eq!(Failure::new(ErrorCode::HTTP_ROUTE_NOT_FOUND).class(), ErrorClass::NotFound);
    /// ```
    #[must_use]
    pub const fn class(&self) -> ErrorClass {
        match self.0 {
            FailureCode::Plain(code) => code.class(),
            FailureCode::RetryAfter(code, _) => code.class(),
        }
    }

    /// The fixed English message of the code (ERR-1.8).
    ///
    /// ```
    /// use ceyx_contracts::error::{ErrorCode, Failure};
    ///
    /// assert_eq!(Failure::new(ErrorCode::INTERNAL).message(), ErrorCode::INTERNAL.message());
    /// ```
    #[must_use]
    pub const fn message(&self) -> &'static str {
        match self.0 {
            FailureCode::Plain(code) => code.message(),
            FailureCode::RetryAfter(code, _) => code.message(),
        }
    }

    /// The wait before trying again, given in `too_many_requests` and `unavailable` only.
    ///
    /// ```
    /// use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
    ///
    /// let wait = RetryAfterSeconds::new(30).unwrap();
    /// let failure = Failure::retry_after(RetryAfterErrorCode::ADM_MAINTENANCE, wait);
    /// assert_eq!(failure.retry_after_seconds(), Some(wait));
    /// assert_eq!(Failure::internal().retry_after_seconds(), None);
    /// ```
    #[must_use]
    pub const fn retry_after_seconds(&self) -> Option<RetryAfterSeconds> {
        match self.0 {
            FailureCode::Plain(_) => None,
            FailureCode::RetryAfter(_, wait) => Some(wait),
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.code_text(), self.message())
    }
}

impl std::error::Error for Failure {}
