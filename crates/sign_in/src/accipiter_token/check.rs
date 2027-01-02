//! The check of a new token against the Accipiter of the installation.

use std::sync::Arc;

use ceyx_accipiter_client::{
    AccessToken, Accipiter, BrakeShare, CallFailure, Caller, PersonCapabilities, TokenStanding,
};
use ceyx_clock_and_randomness::Clock;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::ErrorUpstreamClass;

use super::acceptance::{
    AcceptanceFuture, AccipiterTokens, CheckedToken, TokenAcceptance, TokenRefusal,
};
use super::claims::check_claims;
use crate::attempt::SecretText;

/// The code by which Accipiter asks for silence: it says nothing of the token (SGN-5.7).
const TOO_MANY_FAILURES: &str = "ACC_IDN_TOO_MANY_FAILURES";

/// What gives the share of this server of the brake now (ADM-5.3).
type ShareNow = Box<dyn Fn() -> BrakeShare + Send + Sync>;

/// What hears the capabilities a check read.
type HearCapabilities = Box<dyn Fn(&PersonCapabilities) + Send + Sync>;

/// The check of new tokens by the Accipiter of the installation (SGN-5.2).
pub struct TokenCheck {
    /// The Accipiter.
    accipiter: Arc<dyn Accipiter>,
    /// Its resource identifier, `accipiter.resource`.
    resource: String,
    /// The clock port.
    clock: Arc<dyn Clock>,
    /// The share of the brake.
    share: ShareNow,
    /// What hears the capabilities read.
    hear: HearCapabilities,
}

impl TokenCheck {
    /// The check against `accipiter`, whose resource identifier is `resource`, on `clock`, for a
    /// server whose share of the brake is what `share` gives.
    #[must_use]
    pub fn new(
        accipiter: Arc<dyn Accipiter>,
        resource: String,
        clock: Arc<dyn Clock>,
        share: impl Fn() -> BrakeShare + Send + Sync + 'static,
    ) -> Self {
        Self {
            accipiter,
            resource,
            clock,
            share: Box::new(share),
            hear: Box::new(|_| {}),
        }
    }

    /// The same check, which tells `hear` the capabilities it reads: they state the version of Accipiter
    /// (ADM-4.1).
    #[must_use]
    pub fn telling(mut self, hear: impl Fn(&PersonCapabilities) + Send + Sync + 'static) -> Self {
        self.hear = Box::new(hear);
        self
    }

    /// What Accipiter says of `token`, asked once for its capabilities with it.
    async fn asked(&self, token: &SecretText) -> Result<CheckedToken, Failure> {
        let caller = Caller {
            token: AccessToken::new(token.expose().to_owned()),
            standing: TokenStanding::NotYetAccepted,
            brake: (self.share)(),
        };
        let accepted = CheckedToken {
            acceptance: TokenAcceptance::Accepted,
            refusal: None,
        };
        match self.accipiter.capabilities(&caller).await.outcome {
            Ok(capabilities) => {
                (self.hear)(&capabilities);
                Ok(accepted)
            }
            Err(CallFailure::Neighbor(error)) => Ok(match error.upstream.class {
                _ if error.upstream.code == TOO_MANY_FAILURES => CheckedToken::default(),
                ErrorUpstreamClass::Unauthenticated => {
                    CheckedToken::refused(TokenRefusal::ByAccipiter)
                }
                _ => accepted,
            }),
            Err(CallFailure::Call(failure)) if is_brake(&failure) => Err(failure),
            Err(CallFailure::Call(_)) => Ok(CheckedToken::default()),
        }
    }
}

/// Whether `failure` is that of the brake of this installation on new tokens.
fn is_brake(failure: &Failure) -> bool {
    failure.code_text()
        == ceyx_contracts::error::RetryAfterErrorCode::SIGN_TOO_MANY_FAILURES.as_str()
}

impl AccipiterTokens for TokenCheck {
    fn takes_new(&self) -> Result<(), Failure> {
        self.accipiter.takes_new_tokens((self.share)())
    }

    fn check<'a>(&'a self, token: &'a SecretText) -> AcceptanceFuture<'a> {
        Box::pin(async move {
            match check_claims(token, &self.resource, self.clock.wall_time()) {
                Err(refusal) => Ok(CheckedToken::refused(refusal)),
                Ok(()) => self.asked(token).await,
            }
        })
    }
}

/// The failure of a request of data for a session whose token Accipiter does not take (SGN-5.2).
#[must_use]
pub const fn no_data() -> Failure {
    Failure::new(ErrorCode::SIGN_ACCIPITER_AUDIENCE)
}
