//! The provider's answer at a return address (SGN-3.4, SGN-3.5, REL-5.5): the attempt found, used
//! once, at the issuer entry the answer arrived at, bound to its browser, and its code exchanged.

use std::fmt;
use std::sync::Mutex;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_crypto::sha256;
use ceyx_http_server::CookieValue;
use ceyx_storage::sequence::WriteOutcome;
use ceyx_storage::session::{AttemptState, SealedRead, SealedSteps};

use super::exchange::{Exchange, ExchangedTokens, exchange};
use super::limits::StartLimits;
use super::place::KeptPlace;
use super::record::{AttemptRecord, used_step};
use super::refusal::{AttemptRefusal, FinishFailure, RefusedExchange};
use super::said::ProviderSaid;
use super::scopes::AccipiterScope;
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
            .field(
                "error",
                &self.error.as_deref().map(ProviderSaid::in_parameter),
            )
            .finish_non_exhaustive()
    }
}

/// The issuer entry whose return address an answer arrived at (REL-5.5), with what the attempts of
/// this server are read with. The entry is not taken from the answer as the issuer of the attempt:
/// it must be the entry the attempt keeps.
pub struct ArrivedAt<'a> {
    /// The sealed steps of the server, with its clock and randomness ports (SGN-1.6).
    pub steps: SealedSteps<'a>,
    /// The limits of starting, where the attempt is no longer pending (SGN-3.19).
    pub limits: &'a Mutex<StartLimits>,
    /// The `id` of the entry.
    pub entry: &'a Identifier,
    /// The issuer of the entry.
    pub issuer: &'a str,
    /// Whether the installation has no other entry: only then is an attempt that keeps no `id`,
    /// of a server of 0.3.0, one of this entry.
    pub is_only_entry: bool,
}

/// An answer to an attempt of this browser at the entry whose return address it arrived at, its
/// code not yet exchanged. Its `Debug` shows nothing of it.
pub struct AcceptedAnswer {
    /// The answer.
    answer: ProviderAnswer,
    /// The attempt.
    record: AttemptRecord,
}

impl fmt::Debug for AcceptedAnswer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AcceptedAnswer(..)")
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
    /// The scopes of Accipiter asked for and not given (SGN-12.5).
    pub missing_scopes: Vec<AccipiterScope>,
}

impl ArrivedAt<'_> {
    /// Accepts the provider's `answer` to an attempt in the browser that sends `cookie`
    /// (SGN-3.5), before any call to a provider, in this order: the `state` names an attempt that
    /// opens, is unused and has not expired, and is marked used at once; the attempt is at this
    /// entry (REL-5.5); the cookie is present and its SHA-256 the one kept; `iss`, when present,
    /// equals the issuer of the entry (SGN-3.4).
    ///
    /// # Errors
    ///
    /// [`FinishFailure::Refused`], `CYX_SIGN_FAILED`, with the reason for the log, at the first
    /// check that fails; [`FinishFailure::Failed`] with the failure of storage, unchanged.
    pub async fn accept(
        &self,
        answer: ProviderAnswer,
        cookie: Option<&CookieValue>,
    ) -> Result<AcceptedAnswer, FinishFailure> {
        let state = answer
            .state
            .as_ref()
            .ok_or(FinishFailure::Refused(AttemptRefusal::StateUnknown))?;
        let record = self.use_once(state).await?;
        let refuse = |reason| Err(FinishFailure::Refused(reason));
        let is_of_the_entry = match &record.entry {
            Some(entry) => entry == self.entry,
            None => self.is_only_entry,
        };
        if !is_of_the_entry {
            return refuse(AttemptRefusal::ReturnAddressDifferent);
        }
        match cookie {
            None => return refuse(AttemptRefusal::CookieAbsent),
            Some(value) if sha256(value.bits()) != record.cookie_digest => {
                return refuse(AttemptRefusal::CookieDifferent);
            }
            Some(_) => {}
        }
        if answer.iss.as_ref().is_some_and(|iss| iss != self.issuer) {
            return refuse(AttemptRefusal::IssuerDifferent);
        }
        Ok(AcceptedAnswer { answer, record })
    }

    /// The attempt of `state`, marked used by this call and no other (SGN-3.2).
    async fn use_once(&self, state: &SecretText) -> Result<AttemptRecord, FinishFailure> {
        let refused = |reason| FinishFailure::Refused(reason);
        let digest = sha256(state.expose().as_bytes());
        self.limits
            .lock()
            .map_err(|_| FinishFailure::Failed(Failure::internal()))?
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

impl SignInAttempts<'_> {
    /// Exchanges the code of `accepted`, an answer accepted at the entry of these attempts, at the
    /// provider of the entry, once the answer holds an `iss` when the provider promises one
    /// (SGN-3.4), no error and a code.
    ///
    /// # Errors
    ///
    /// The [`AttemptRefusal`] of the first check that fails, `CYX_SIGN_FAILED`, with what the
    /// provider said (SGN-12.1).
    pub async fn exchange_code(
        &self,
        accepted: AcceptedAnswer,
    ) -> Result<AcceptedAttempt, RefusedExchange> {
        let AcceptedAnswer { answer, record } = accepted;
        if answer.iss.is_none() && self.provider.states_issuer_in_answer() {
            return Err(AttemptRefusal::IssuerAbsent.into());
        }
        if let Some(error) = &answer.error {
            return Err(RefusedExchange {
                reason: AttemptRefusal::ProviderError,
                said: ProviderSaid::in_parameter(error),
            });
        }
        let code = answer.code.ok_or(AttemptRefusal::CodeAbsent)?;
        let Exchange {
            tokens,
            missing_scopes,
        } = exchange(self, &code, &record.verifier)
            .await
            .map_err(|said| RefusedExchange {
                reason: AttemptRefusal::ExchangeFailed,
                said,
            })?;
        Ok(AcceptedAttempt {
            tokens,
            nonce: record.nonce,
            place: record.place,
            missing_scopes,
        })
    }
}
