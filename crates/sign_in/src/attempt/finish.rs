//! The provider's answer at the return address (SGN-3.4, SGN-3.5): the attempt found, used
//! once, bound to its browser, and its code exchanged.

use std::fmt;

use ceyx_crypto::sha256;
use ceyx_http_server::CookieValue;
use ceyx_storage::sequence::WriteOutcome;
use ceyx_storage::session::{AttemptState, SealedRead};

use super::exchange::{ExchangedTokens, exchange};
use super::place::KeptPlace;
use super::record::{AttemptRecord, used_step};
use super::refusal::{AttemptRefusal, FinishFailure};
use super::start::SignInAttempts;
use super::values::SecretText;

/// The parameters of the provider's answer at the return address, decoded. Any other
/// parameter, a return address included, is not read (SGN-3.3). Its `Debug` shows nothing of
/// the code or the `state`.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct ProviderAnswer {
    /// `state`.
    pub state: Option<SecretText>,
    /// `code`.
    pub code: Option<SecretText>,
    /// `iss` (RFC 9207).
    pub iss: Option<String>,
    /// `error`, when the provider answered one.
    pub error: Option<String>,
}

impl fmt::Debug for ProviderAnswer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ProviderAnswer")
            .field("iss", &self.iss)
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}

/// An attempt whose answer was accepted and whose code was exchanged: what the validation of
/// the ID token (SGN-3.6) and the session need.
#[derive(Debug)]
pub struct AcceptedAttempt {
    /// The tokens of the exchange.
    pub tokens: ExchangedTokens,
    /// The attempt's `nonce` (SGN-3.16).
    pub nonce: SecretText,
    /// The place kept with the attempt, never one of the answer (SGN-3.3).
    pub place: KeptPlace,
}

impl SignInAttempts<'_> {
    /// Accepts the provider's `answer` to an attempt in the browser that sends `cookie`
    /// (SGN-3.5), in this order: the `state` names an attempt that opens, is unused and has not
    /// expired, and is marked used at once; the cookie is present and its SHA-256 the one kept;
    /// `iss`, when present or promised by the provider, equals the issuer (SGN-3.4); the answer
    /// carries no error and a code; the code is exchanged.
    ///
    /// # Errors
    ///
    /// [`FinishFailure::Refused`], `CYX_SIGN_FAILED`, with the reason for the log, at the first
    /// check that fails; [`FinishFailure::Failed`] with the failure of storage, unchanged.
    pub async fn finish(
        &self,
        answer: &ProviderAnswer,
        cookie: Option<&CookieValue>,
    ) -> Result<AcceptedAttempt, FinishFailure> {
        let state = answer
            .state
            .as_ref()
            .ok_or(FinishFailure::Refused(AttemptRefusal::StateUnknown))?;
        let record = self.use_once(state).await?;
        let refuse = |reason| Err(FinishFailure::Refused(reason));
        match cookie {
            None => return refuse(AttemptRefusal::CookieAbsent),
            Some(value) if sha256(value.bits()) != record.cookie_digest => {
                return refuse(AttemptRefusal::CookieDifferent);
            }
            Some(_) => {}
        }
        match &answer.iss {
            Some(iss) if iss != self.provider.issuer() => {
                return refuse(AttemptRefusal::IssuerDifferent);
            }
            None if self.provider.states_issuer_in_answer() => {
                return refuse(AttemptRefusal::IssuerAbsent);
            }
            _ => {}
        }
        if answer.error.is_some() {
            return refuse(AttemptRefusal::ProviderError);
        }
        let Some(code) = &answer.code else {
            return refuse(AttemptRefusal::CodeAbsent);
        };
        let tokens = exchange(self, code, &record.verifier)
            .await
            .ok_or(FinishFailure::Refused(AttemptRefusal::ExchangeFailed))?;
        Ok(AcceptedAttempt {
            tokens,
            nonce: record.nonce,
            place: record.place,
        })
    }

    /// The attempt of `state`, marked used by this call and no other (SGN-3.2).
    async fn use_once(&self, state: &SecretText) -> Result<AttemptRecord, FinishFailure> {
        let refused = |reason| FinishFailure::Refused(reason);
        let digest = sha256(state.expose().as_bytes());
        self.limits()
            .map_err(FinishFailure::Failed)?
            .settle(&digest);
        let sequence = AttemptState::from_bytes(state.expose().as_bytes().to_vec())
            .sequence()
            .map_err(FinishFailure::Failed)?;
        let step = match self.steps.end(&sequence, None).await {
            Ok(SealedRead::Found(step)) => step,
            Ok(SealedRead::Absent) => return Err(refused(AttemptRefusal::StateUnknown)),
            Ok(SealedRead::NotOpened) => return Err(refused(AttemptRefusal::NotOpened)),
            Err(failure) => return Err(FinishFailure::Failed(failure)),
        };
        if step.number().get() != 1 {
            return Err(refused(AttemptRefusal::StateUsed));
        }
        let record = step
            .document()
            .body
            .as_ref()
            .and_then(AttemptRecord::read)
            .ok_or(refused(AttemptRefusal::NotOpened))?;
        if self.steps.clock.wall_time() >= record.expires {
            return Err(refused(AttemptRefusal::StateExpired));
        }
        match self.steps.write(&sequence, Some(&step), used_step()).await {
            Ok(Ok(WriteOutcome::Written(_))) => Ok(record),
            Ok(_) => Err(refused(AttemptRefusal::StateUsed)),
            Err(failure) => Err(FinishFailure::Failed(failure)),
        }
    }
}
