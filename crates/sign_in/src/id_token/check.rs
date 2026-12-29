//! The nine checks of the ID token and the refusal of a token (SGN-3.6).

use ceyx_contracts::error::{ErrorCode, Failure};

use crate::attempt::{ProviderSaid, SignInRefusal};

/// One of the nine checks of the ID token, SGN-3.9 to SGN-3.17 (SGN-3.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdTokenCheck {
    /// SGN-3.9: it is at most 16 KiB and a signed JWT in compact form.
    SizeAndForm,
    /// SGN-3.10: its algorithm is one the configuration accepts.
    Algorithm,
    /// SGN-3.11: its signature is valid with the key of the issuer found by `kid`.
    Signature,
    /// SGN-3.12: `iss` equals the configured issuer.
    Issuer,
    /// SGN-3.13: `aud` contains the client identifier.
    Audience,
    /// SGN-3.14: `azp`, when present, equals the client identifier.
    AuthorizedParty,
    /// SGN-3.15: `exp` is present and not passed; `iat` and `nbf` are not in the future.
    Times,
    /// SGN-3.16: `nonce` equals the attempt's.
    Nonce,
    /// SGN-3.17: `sub` is present, of 1 to 200 characters.
    Subject,
}

impl IdTokenCheck {
    /// The nine checks, in the order they are made (SGN-3.6).
    pub const IN_ORDER: [Self; 9] = [
        Self::SizeAndForm,
        Self::Algorithm,
        Self::Signature,
        Self::Issuer,
        Self::Audience,
        Self::AuthorizedParty,
        Self::Times,
        Self::Nonce,
        Self::Subject,
    ];

    /// The name of the check, for the log (SGN-3.6).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SizeAndForm => "size_and_form",
            Self::Algorithm => "algorithm",
            Self::Signature => "signature",
            Self::Issuer => "issuer",
            Self::Audience => "audience",
            Self::AuthorizedParty => "authorized_party",
            Self::Times => "times",
            Self::Nonce => "nonce",
            Self::Subject => "subject",
        }
    }
}

/// An ID token refused: the first check that failed (SGN-3.6). The person sees only
/// `CYX_SIGN_FAILED`; the check goes to the log. It holds nothing of the token (SGN-1.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdTokenRefusal {
    /// The first check that failed.
    check: IdTokenCheck,
    /// Whether the check failed because no key of the issuer has the `kid` of the token.
    key_unknown: bool,
}

impl IdTokenRefusal {
    /// The refusal by `check`.
    pub(super) const fn by(check: IdTokenCheck) -> Self {
        Self {
            check,
            key_unknown: false,
        }
    }

    /// The refusal by SGN-3.11 of a token whose `kid` names no key of the issuer.
    pub(super) const fn by_unknown_key() -> Self {
        Self {
            check: IdTokenCheck::Signature,
            key_unknown: true,
        }
    }

    /// The first check that failed, for the log (SGN-3.6).
    #[must_use]
    pub const fn check(self) -> IdTokenCheck {
        self.check
    }

    /// Whether no key of the issuer has the `kid` of the token: the one refusal after which
    /// the holder of the keys may read them again (SGN-2.2).
    #[must_use]
    pub const fn key_unknown(self) -> bool {
        self.key_unknown
    }

    /// The refusal for the log (SGN-3.6, SGN-12.1): the name of the check.
    #[must_use]
    pub fn refusal(self) -> SignInRefusal {
        SignInRefusal::by_check(self.check.as_str(), ProviderSaid::default())
    }

    /// The failure the person's request answers: `CYX_SIGN_FAILED` (SGN-3.6).
    #[must_use]
    pub fn failure(self) -> Failure {
        Failure::new(ErrorCode::SIGN_FAILED)
    }
}
