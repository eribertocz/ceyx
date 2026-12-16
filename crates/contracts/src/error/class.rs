//! The classes of an error (ERR-2.3, CON-13.3) and the severities of a finding.

/// The class of an error: one meaning, one HTTP status and one behavior of the interface
/// (ERR-2.3). The variants are in the order of ERR-2.3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ErrorClass {
    /// What was sent breaks a contract.
    InvalidDocument,
    /// No valid session or token.
    NotSignedIn,
    /// The role, the folder or the scope does not allow it.
    NotAllowed,
    /// Does not exist, or is someone else's.
    NotFound,
    /// Someone changed it first.
    Conflict,
    /// A metric, a field or a resource the panel names is gone.
    ModelChanged,
    /// Too large or too many for a limit.
    Limit,
    /// A limit of use.
    TooManyRequests,
    /// Took longer than the time allowed.
    Timeout,
    /// Cancelled by the person or by leaving.
    Cancelled,
    /// A neighbor or storage cannot be reached, or the server is overloaded.
    Unavailable,
    /// A result failed the checks of its receipt.
    ReceiptInvalid,
    /// A function of a later version.
    NotYetAvailable,
    /// Unexpected.
    Internal,
}

impl ErrorClass {
    /// Every class, in the order of ERR-2.3.
    pub const ALL: [Self; 14] = [
        Self::InvalidDocument,
        Self::NotSignedIn,
        Self::NotAllowed,
        Self::NotFound,
        Self::Conflict,
        Self::ModelChanged,
        Self::Limit,
        Self::TooManyRequests,
        Self::Timeout,
        Self::Cancelled,
        Self::Unavailable,
        Self::ReceiptInvalid,
        Self::NotYetAvailable,
        Self::Internal,
    ];

    /// The name of the class, in `snake_case`, as ERR-2.3 writes it.
    ///
    /// ```
    /// use ceyx_contracts::error::ErrorClass;
    ///
    /// assert_eq!(ErrorClass::NotSignedIn.name(), "not_signed_in");
    /// ```
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::InvalidDocument => "invalid_document",
            Self::NotSignedIn => "not_signed_in",
            Self::NotAllowed => "not_allowed",
            Self::NotFound => "not_found",
            Self::Conflict => "conflict",
            Self::ModelChanged => "model_changed",
            Self::Limit => "limit",
            Self::TooManyRequests => "too_many_requests",
            Self::Timeout => "timeout",
            Self::Cancelled => "cancelled",
            Self::Unavailable => "unavailable",
            Self::ReceiptInvalid => "receipt_invalid",
            Self::NotYetAvailable => "not_yet_available",
            Self::Internal => "internal",
        }
    }

    /// The HTTP status of the class (ERR-2.3).
    ///
    /// ```
    /// use ceyx_contracts::error::ErrorClass;
    ///
    /// assert_eq!(ErrorClass::NotFound.http_status(), 404);
    /// assert_eq!(ErrorClass::Internal.http_status(), 500);
    /// ```
    #[must_use]
    pub const fn http_status(self) -> u16 {
        match self {
            Self::InvalidDocument => 400,
            Self::NotSignedIn => 401,
            Self::NotAllowed => 403,
            Self::NotFound => 404,
            Self::Conflict | Self::Cancelled => 409,
            Self::ModelChanged | Self::Limit => 422,
            Self::TooManyRequests => 429,
            Self::Timeout => 504,
            Self::Unavailable => 503,
            Self::ReceiptInvalid => 502,
            Self::NotYetAvailable => 501,
            Self::Internal => 500,
        }
    }
}

/// The severity of a finding of the check, from the Class cell `finding: …` of the registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FindingSeverity {
    /// The finding blocks publishing (`finding: blocks`).
    Blocks,
    /// The finding warns (`finding: warning`).
    Warning,
    /// The finding advises (`finding: advice`).
    Advice,
}
