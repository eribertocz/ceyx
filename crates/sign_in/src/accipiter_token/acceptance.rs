//! What is known of a token of Accipiter, and the port that finds it out.

use std::future::Future;
use std::pin::Pin;

use ceyx_contracts::error::{ErrorCode, Failure};

use crate::attempt::SecretText;

/// Whether Accipiter takes the access token of a session (SGN-5.2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TokenAcceptance {
    /// It was not found out: Accipiter did not answer.
    #[default]
    Unknown,
    /// Accipiter took it.
    Accepted,
    /// It is not one Accipiter takes: it is never sent, or never again, and the person has no data.
    Refused,
    /// Accipiter took it once and then refused it: it is renewed at once, one time (ERR-3.4).
    RefusedInUse,
}

impl TokenAcceptance {
    /// Its name in the body of a session, none when it is unknown.
    pub(crate) const fn name(self) -> Option<&'static str> {
        match self {
            Self::Unknown => None,
            Self::Accepted => Some("accepted"),
            Self::Refused => Some("refused"),
            Self::RefusedInUse => Some("refused_in_use"),
        }
    }

    /// The acceptance named `name`; a name nobody knows is unknown.
    pub(crate) fn of(name: Option<&str>) -> Self {
        [Self::Accepted, Self::Refused, Self::RefusedInUse]
            .into_iter()
            .find(|known| known.name() == name)
            .unwrap_or_default()
    }
}

/// Why a token is not one Accipiter takes: what the line of the technical log names (SGN-5.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenRefusal {
    /// It is not a token whose claims can be read.
    NotReadable,
    /// Its `aud` lacks the identifier of Accipiter.
    Audience,
    /// Its `exp` passed.
    Expired,
    /// It lives more than an hour.
    TooLong,
    /// Accipiter answered `invalid_token`.
    ByAccipiter,
}

impl TokenRefusal {
    /// The event of the line of the technical log.
    #[must_use]
    pub const fn event(self) -> &'static str {
        match self {
            Self::NotReadable => "accipiter_token_refused.not_readable",
            Self::Audience => "accipiter_token_refused.audience",
            Self::Expired => "accipiter_token_refused.expired",
            Self::TooLong => "accipiter_token_refused.too_long",
            Self::ByAccipiter => "accipiter_token_refused.by_accipiter",
        }
    }

    /// Writes the line, for the administrator, of the request `request_id` when there is one: never
    /// the token nor a claim (SGN-1.3).
    pub fn log(self, request_id: Option<uuid::Uuid>) {
        let event = self.event();
        let code = Failure::new(ErrorCode::SIGN_ACCIPITER_AUDIENCE).code_text();
        if let Some(request_id) = request_id {
            tracing::warn!(event, code, %request_id);
        } else {
            tracing::warn!(event, code);
        }
    }
}

/// What a check found.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheckedToken {
    /// Whether Accipiter takes the token.
    pub acceptance: TokenAcceptance,
    /// Why not, when it does not.
    pub refusal: Option<TokenRefusal>,
}

impl CheckedToken {
    /// The token that `refusal` keeps from Accipiter.
    pub(crate) const fn refused(refusal: TokenRefusal) -> Self {
        Self {
            acceptance: TokenAcceptance::Refused,
            refusal: Some(refusal),
        }
    }
}

/// The future of a check.
pub type AcceptanceFuture<'a> =
    Pin<Box<dyn Future<Output = Result<CheckedToken, Failure>> + Send + 'a>>;

/// Finds out whether Accipiter takes a new token (SGN-5.2, SGN-5.7).
pub trait AccipiterTokens: Send + Sync {
    /// Whether a new token may be sent now: a renewal waits until it may.
    ///
    /// # Errors
    ///
    /// `CYX_SIGN_TOO_MANY_FAILURES` or `CYX_SIGN_ACCIPITER_BRAKED`, with how long is left.
    fn takes_new(&self) -> Result<(), Failure>;

    /// Checks `token`, just obtained. An Accipiter that does not answer leaves it unknown.
    ///
    /// # Errors
    ///
    /// `CYX_SIGN_TOO_MANY_FAILURES` while the brake of SGN-5.7 lets no new token out: a sign-in is
    /// answered with it.
    fn check<'a>(&'a self, token: &'a SecretText) -> AcceptanceFuture<'a>;
}

/// An installation whose configuration has no Accipiter: no token is sent.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoAccipiter;

impl AccipiterTokens for NoAccipiter {
    fn takes_new(&self) -> Result<(), Failure> {
        Ok(())
    }

    fn check<'a>(&'a self, _: &'a SecretText) -> AcceptanceFuture<'a> {
        Box::pin(std::future::ready(Ok(CheckedToken::default())))
    }
}
