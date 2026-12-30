//! Why an answer of the provider was refused (SGN-3.5): one code for the person, the reason
//! for the log.

use ceyx_contracts::error::{ErrorCode, Failure};

use super::reason::{RefusalReason, SignInRefusal};
use super::said::ProviderSaid;

/// The reason an answer at the return address was refused. The person sees only
/// `CYX_SIGN_FAILED`; the reason goes to the log (SGN-3.5). It holds no value of the answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttemptRefusal {
    /// The answer has no `state`, or its `state` names no attempt.
    StateUnknown,
    /// The attempt was already used.
    StateUsed,
    /// The attempt expired.
    StateExpired,
    /// The stored step of the attempt does not open, or holds no attempt (STO-7.6).
    NotOpened,
    /// The answer arrived at the return address of an issuer entry that is not the one of its
    /// attempt (REL-5.5, RFC 9700 section 4.4).
    ReturnAddressDifferent,
    /// The request sends no cookie of the attempt.
    CookieAbsent,
    /// The cookie sent is not the attempt's.
    CookieDifferent,
    /// The answer's `iss` is not the issuer of the entry of the attempt (SGN-3.4).
    IssuerDifferent,
    /// The answer has no `iss`, which the provider states in every answer (RFC 9207).
    IssuerAbsent,
    /// The answer carries an error.
    ProviderError,
    /// The answer has no code.
    CodeAbsent,
    /// The code could not be exchanged.
    ExchangeFailed,
}

impl AttemptRefusal {
    /// The name of the reason, for the log.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::StateUnknown => "state_unknown",
            Self::StateUsed => "state_used",
            Self::StateExpired => "state_expired",
            Self::NotOpened => "attempt_not_opened",
            Self::ReturnAddressDifferent => "return_address_different",
            Self::CookieAbsent => "cookie_absent",
            Self::CookieDifferent => "cookie_different",
            Self::IssuerDifferent => "issuer_different",
            Self::IssuerAbsent => "issuer_absent",
            Self::ProviderError => RefusalReason::ProviderError.as_str(),
            Self::CodeAbsent => "code_absent",
            Self::ExchangeFailed => RefusalReason::ExchangeFailed.as_str(),
        }
    }

    /// The refusal for the log, the provider having said `said` (SGN-12.1).
    #[must_use]
    pub fn having_said(self, said: ProviderSaid) -> SignInRefusal {
        match self {
            Self::ProviderError => SignInRefusal::explained(RefusalReason::ProviderError, said),
            Self::ExchangeFailed => SignInRefusal::explained(RefusalReason::ExchangeFailed, said),
            check => SignInRefusal::by_check(check.as_str(), said),
        }
    }
}

/// An accepted answer whose code was not exchanged: `CYX_SIGN_FAILED` (SGN-3.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RefusedExchange {
    /// The reason.
    pub reason: AttemptRefusal,
    /// What the provider said.
    pub said: ProviderSaid,
}

impl RefusedExchange {
    /// The refusal for the log (SGN-12.1).
    #[must_use]
    pub fn refusal(self) -> SignInRefusal {
        self.reason.having_said(self.said)
    }
}

impl From<AttemptRefusal> for RefusedExchange {
    fn from(reason: AttemptRefusal) -> Self {
        Self {
            reason,
            said: ProviderSaid::default(),
        }
    }
}

/// How accepting an answer failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FinishFailure {
    /// The answer was refused: `CYX_SIGN_FAILED` (SGN-3.5).
    Refused(AttemptRefusal),
    /// Storage failed.
    Failed(Failure),
}

impl FinishFailure {
    /// The failure the person's request answers.
    #[must_use]
    pub fn failure(&self) -> Failure {
        match self {
            Self::Refused(_) => Failure::new(ErrorCode::SIGN_FAILED),
            Self::Failed(failure) => *failure,
        }
    }
}
