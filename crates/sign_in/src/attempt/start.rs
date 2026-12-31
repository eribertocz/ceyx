//! Starting an attempt (SGN-3.1 to SGN-3.4, SGN-5.1): its authorization request, the
//! address the person is sent to and the attempt the server keeps.

use std::time::Duration;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_crypto::sha256;
use ceyx_http_server::{CookieName, CookieValue, RedirectAddress, SetCookie};
use ceyx_storage::sequence::WriteOutcome;
use ceyx_storage::session::{AttemptState, SealedSteps};

use super::admission::AdmittedStart;
use super::client::ClientIdentity;
use super::discovery::ProviderMetadata;
use super::encoding::form;
use super::json::{Member, members, text};
use super::place::{KeptPlace, ReturnAddress};
use super::provider::{ProviderCalls, provider_unavailable};
use super::reason::{RefusalReason, SignInRefusal};
use super::record::AttemptRecord;
use super::resource::ResourceIndicator;
use super::said::ProviderSaid;
use super::values::AttemptValues;

/// The scopes asked for (SGN-5.1, SGN-2.6): `openid`, which `OpenID Connect` needs, and the
/// scopes of Accipiter of 0.2.0.
pub const SCOPE: &str = "openid accipiter:discover accipiter:query";

/// The settings of the attempts at one issuer entry of the installation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttemptSettings {
    /// The `id` of the entry, which each attempt keeps (REL-5.4).
    pub entry: Identifier,
    /// The return address of the entry (SGN-3.3, REL-5.5).
    pub return_address: ReturnAddress,
    /// Accipiter as the authorization request names it, `accipiter.resource`, the same for every
    /// entry; `None` when it is no address or not configured, and then not sent (SGN-5.1).
    pub resource: Option<ResourceIndicator>,
    /// How long an attempt is kept, `sign_in.attempt_life` [Default: 10 minutes] (SGN-3.2).
    pub life: Duration,
}

/// The attempts of one server at one issuer entry: its sealed steps and the provider of the entry.
pub struct SignInAttempts<'a> {
    /// The sealed steps of the server, with its clock and randomness ports (SGN-1.6).
    pub steps: SealedSteps<'a>,
    /// The calls to the provider.
    pub calls: &'a dyn ProviderCalls,
    /// The provider, as discovered (SGN-2.2).
    pub provider: &'a ProviderMetadata,
    /// Ceyx as its client (SGN-1.1).
    pub client: &'a ClientIdentity,
    /// The settings of the entry.
    pub settings: &'a AttemptSettings,
}

/// An attempt started: where the person is sent, and the cookie that binds the attempt to
/// their browser (SGN-3.2).
#[derive(Debug)]
pub struct StartedAttempt {
    /// The address of the provider's authorization endpoint for the attempt.
    pub address: RedirectAddress,
    /// The cookie `__Host-ceyx-signin` with 256 random bits.
    pub cookie: SetCookie,
}

/// How a start failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartFailure {
    /// The pushed request failed: `CYX_SIGN_PROVIDER_UNAVAILABLE` (SGN-3.5), with the refusal for
    /// the log (SGN-12.2).
    Refused(SignInRefusal),
    /// Storage or a port failed, which is not a refusal the log explains (SGN-12.1).
    Failed(Failure),
}

impl StartFailure {
    /// The pushed request failed for `reason`, the provider having said `said`.
    fn pushed(reason: RefusalReason, said: ProviderSaid) -> Self {
        Self::Refused(SignInRefusal::explained(reason, said))
    }

    /// The failure the person's request answers.
    #[must_use]
    pub fn failure(self) -> Failure {
        match self {
            Self::Refused(_) => provider_unavailable(),
            Self::Failed(failure) => failure,
        }
    }
}

impl From<Failure> for StartFailure {
    fn from(failure: Failure) -> Self {
        Self::Failed(failure)
    }
}

impl SignInAttempts<'_> {
    /// Starts the attempt `admitted` by the limits, for a person going to `place` (SGN-3).
    ///
    /// Its authorization request asks for the code with PKCE `S256` (SGN-3.1), the scopes of
    /// [`SCOPE`] and, when its name is an address, Accipiter as `resource` (SGN-5.1), with its own
    /// `state` and `nonce` and the fixed return address of the entry (SGN-3.2, SGN-3.3); it
    /// is pushed to the provider when the provider offers it (SGN-3.4). The attempt is then kept
    /// with the `id` of the entry, sealed, in the sequence named by its `state` (SGN-3.2,
    /// REL-5.4).
    ///
    /// # Errors
    ///
    /// [`StartFailure::Refused`], `CYX_SIGN_PROVIDER_UNAVAILABLE`, when the pushed request fails
    /// (nothing is stored); the failure of storage or of a port, unchanged.
    pub async fn start(
        &self,
        admitted: AdmittedStart<'_>,
        place: KeptPlace,
    ) -> Result<StartedAttempt, StartFailure> {
        let started = self.keep(&admitted.values, &admitted.cookie, place).await?;
        admitted.stays_pending();
        Ok(started)
    }

    /// Sends the authorization request of `values` and keeps the attempt.
    async fn keep(
        &self,
        values: &AttemptValues,
        cookie: &CookieValue,
        place: KeptPlace,
    ) -> Result<StartedAttempt, StartFailure> {
        let address = self.authorization_address(values).await?;
        let wall = self.steps.clock.wall_time();
        let expires = (wall + self.settings.life).ok_or_else(Failure::internal)?;
        let record = AttemptRecord {
            entry: Some(self.settings.entry.clone()),
            nonce: values.nonce.clone(),
            verifier: values.verifier.clone(),
            cookie_digest: sha256(cookie.bits()),
            place,
            expires,
        };
        let step = record.step().ok_or_else(Failure::internal)?;
        let sequence =
            AttemptState::from_bytes(values.state.expose().as_bytes().to_vec()).sequence()?;
        match self.steps.write(&sequence, None, step).await? {
            Ok(WriteOutcome::Written(_)) => Ok(StartedAttempt {
                address: RedirectAddress::new(address).ok_or_else(Failure::internal)?,
                cookie: SetCookie::Set(CookieName::SignInAttempt, cookie.clone()),
            }),
            _ => Err(Failure::internal().into()),
        }
    }

    /// The address the person is sent to: the authorization endpoint with the request, or with
    /// the `request_uri` of the pushed request when the provider offers it (RFC 9126).
    async fn authorization_address(&self, values: &AttemptValues) -> Result<String, StartFailure> {
        let challenge = values.challenge();
        let mut request = vec![
            ("response_type", "code"),
            ("client_id", self.client.client_id()),
            ("redirect_uri", self.settings.return_address.as_str()),
            ("scope", SCOPE),
            ("state", values.state.expose()),
            ("nonce", values.nonce.expose()),
            ("code_challenge", challenge.as_str()),
            ("code_challenge_method", "S256"),
        ];
        if let Some(resource) = &self.settings.resource {
            request.push(("resource", resource.as_str()));
        }
        let query = match self.provider.pushed_authorization_request_endpoint() {
            None => form(&request),
            Some(endpoint) => {
                let request_uri = self.push(endpoint, &request).await?;
                form(&[
                    ("client_id", self.client.client_id()),
                    ("request_uri", &request_uri),
                ])
            }
        };
        let endpoint = self.provider.authorization_endpoint();
        let separator = if endpoint.contains('?') { '&' } else { '?' };
        Ok(format!("{endpoint}{separator}{query}"))
    }

    /// Pushes `request` to `endpoint` and answers its `request_uri` (RFC 9126 section 2).
    ///
    /// # Errors
    ///
    /// `pushed_request_refused` when the provider answers an error, `pushed_request_failed` when it
    /// gives no answer or one without a `request_uri` (SGN-12.2); a failure of a port, unchanged.
    async fn push(&self, endpoint: &str, request: &[(&str, &str)]) -> Result<String, StartFailure> {
        let ports = (self.steps.clock, self.steps.randomness);
        let call =
            self.client
                .form_request(endpoint, self.provider.token_endpoint(), request, ports)?;
        let failed = |said| StartFailure::pushed(RefusalReason::PushedRequestFailed, said);
        let Ok(reply) = self.calls.call(call).await? else {
            return Err(failed(ProviderSaid::default()));
        };
        let said = ProviderSaid::in_reply(&reply);
        if !matches!(reply.status, 200 | 201) {
            let reason = RefusalReason::PushedRequestRefused;
            return Err(StartFailure::pushed(reason, said));
        }
        let members = members(&reply.body).ok_or_else(|| failed(said))?;
        match text(&members, "request_uri") {
            Member::Present(request_uri) if !request_uri.is_empty() => Ok(request_uri.to_owned()),
            _ => Err(failed(said)),
        }
    }
}
