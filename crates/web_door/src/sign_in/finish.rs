//! `GET /signin/return` (SGN-3.5 to SGN-3.8, SGN-3.18, SGN-3.20, SGN-3.21, CON-45.4,
//! CON-45.5): the provider's answer accepted once, the ID token validated, the groups and the
//! role, the person's record, the session, and the page that navigates to the kept path.

use std::sync::Arc;

use ceyx_activity_log::record::{Act, Door, Ended, RecordedAct};
use ceyx_contracts::error::{ErrorClass, ErrorCode, Failure};
use ceyx_contracts::generated::SessionsSessionKind;
use ceyx_http_server::{CookieName, InboundRequest, Reply, SetCookie, request_cookie};
use ceyx_roles::Groups;
use ceyx_sign_in::attempt::{
    AcceptedAttempt, AttemptRefusal, FinishFailure, GroupsSource, KeptPlace, ProviderAnswer,
    SecretText, read_user_information,
};
use ceyx_sign_in::id_token::{
    ExpectedNonce, IdTokenExpectations, IdTokenRefusal, ValidatedIdToken, sign_in_person,
    validate_id_token,
};
use ceyx_sign_in::session::{NewSession, device_kind};
use ceyx_telemetry::Outcome;

use super::log::refused;
use super::page::{failure_page, navigation_page};
use super::provider::KnownProvider;
use super::query::parameter;
use super::routes::SignInRoutes;

/// Why a return failed: the name of the refusal the log names (CON-45.5), if it was one, and
/// the failure the page carries (CON-43.4).
struct ReturnRefusal {
    /// The name of the refusal of the attempt or of the failed check of the ID token; none
    /// for a failure that is not a refusal of SGN-3.5, which writes no line of CON-45.5.
    refusal: Option<&'static str>,
    /// The failure answered.
    failure: Failure,
}

impl ReturnRefusal {
    /// The refusal named `refusal`, answered `CYX_SIGN_FAILED` (SGN-3.5, SGN-3.6, SGN-3.21).
    fn sign_failed(refusal: &'static str) -> Self {
        Self {
            refusal: Some(refusal),
            failure: Failure::new(ErrorCode::SIGN_FAILED),
        }
    }

    /// The failure `failure` answered unchanged, which is not a refusal (SGN-3.8, SGN-3.20).
    const fn answered(failure: Failure) -> Self {
        Self {
            refusal: None,
            failure,
        }
    }
}

impl SignInRoutes<'_, '_> {
    /// The answer of `GET /signin/return`: the page that navigates to the kept path, with the
    /// session cookie set (SGN-3.18); or, at the first failure, one log line (CON-45.5) and the
    /// page of CON-43.4. Every answer clears the attempt cookie (CON-45.4).
    pub(super) async fn finish(&self, request: &InboundRequest) -> Reply {
        let reply = match self.signed_in(request).await {
            Ok((place, session_cookie)) => {
                self.refusals.signed_in(Outcome::Ok);
                navigation_page(place.as_str()).with_cookie(session_cookie)
            }
            Err(refusal) => {
                let class = refusal.failure.class();
                self.refusals.signed_in(Outcome::Error(class));
                if is_refusal(refusal.failure) {
                    self.refusals.refused();
                }
                if let Some(name) = refusal.refusal {
                    refused(name, refusal.failure.code_text(), request.request_id);
                }
                failure_page(refusal.failure, request.request_id)
            }
        };
        reply.with_cookie(SetCookie::Clear(CookieName::SignInAttempt))
    }

    /// Signs in the person of the provider's answer to `request`: the kept place and the
    /// session cookie, once `sign_in` is recorded (ROL-7.1, CON-15.4); when it cannot be, the
    /// new session is ended again and the return answers `CYX_ACT_UNAVAILABLE`. The provider unreachable at the return fails the exchange of the code:
    /// the refusal `exchange_failed`, `CYX_SIGN_FAILED` (SGN-3.5).
    async fn signed_in(
        &self,
        request: &InboundRequest,
    ) -> Result<(KeptPlace, SetCookie), ReturnRefusal> {
        let provider = self
            .provider
            .current(&self.provider_source())
            .await
            .map_err(|_| ReturnRefusal::sign_failed(AttemptRefusal::ExchangeFailed.as_str()))?;
        let answer = provider_answer(&request.head.target);
        let cookie = request_cookie(&request.head, CookieName::SignInAttempt);
        let accepted = self
            .attempts(&provider)
            .finish(&answer, cookie.as_ref())
            .await
            .map_err(|failure| attempt_refusal(&failure))?;
        let token = self.validated(&provider, &accepted).await?;
        let groups = self
            .groups(&provider, &token, &accepted.tokens.access_token)
            .await?;
        let person = sign_in_person(&self.step_writer(), &token, groups, self.grants)
            .await
            .map_err(ReturnRefusal::answered)?;
        let device = device_kind(&request.head);
        let kind = SessionsSessionKind::Person;
        let new = NewSession::at_sign_in(&person, &token, accepted.tokens, kind, device);
        let mut feed = self.feed.lock().await;
        let mut memory = self.memory.lock().await;
        let created = self
            .sessions()
            .create(&mut feed, &mut memory, new)
            .await
            .map_err(ReturnRefusal::answered)?;
        let person = &created.session.record().entry.person;
        let act = Act::of_person(
            RecordedAct::SignIn,
            person.issuer(),
            person.subject(),
            Door::Browser,
            request.request_id,
        )
        .map_err(ReturnRefusal::answered)?;
        if let Err(failure) = self.recorder.ended(&act, Ended::Done).await {
            let _ = self
                .sessions()
                .end(&mut feed, &mut memory, &created.session)
                .await;
            return Err(ReturnRefusal::answered(failure));
        }
        Ok((accepted.place, created.cookie))
    }

    /// The ID token of `accepted`, validated with the keys of `provider` (SGN-3.6); when no key
    /// has its `kid`, validated once more with the keys read again, if they may be (SGN-2.2).
    async fn validated(
        &self,
        provider: &Arc<KnownProvider>,
        accepted: &AcceptedAttempt,
    ) -> Result<ValidatedIdToken, ReturnRefusal> {
        match self.validate(provider, accepted) {
            Err(refusal) if refusal.key_unknown() => {
                let source = self.provider_source();
                match self.provider.after_unknown_key(&source, provider).await {
                    Some(again) => self.validate(&again, accepted).map_err(token_refusal),
                    None => Err(token_refusal(refusal)),
                }
            }
            outcome => outcome.map_err(token_refusal),
        }
    }

    /// The ID token of `accepted` checked against the keys of `provider`, now.
    fn validate(
        &self,
        provider: &KnownProvider,
        accepted: &AcceptedAttempt,
    ) -> Result<ValidatedIdToken, IdTokenRefusal> {
        let expected = IdTokenExpectations {
            issuer: &self.identity.issuer,
            client_id: self.identity.client.client_id(),
            algorithms: &self.identity.algorithms,
            keys: provider.keys.set(),
            nonce: ExpectedNonce::OfAttempt(&accepted.nonce),
            now: self.clock.wall_time(),
        };
        validate_id_token(&accepted.tokens.id_token, &expected)
    }

    /// The groups of the person of `token` (SGN-2.4): from the ID token, or from the user
    /// information endpoint asked once with `access_token` (SGN-3.21).
    async fn groups(
        &self,
        provider: &KnownProvider,
        token: &ValidatedIdToken,
        access_token: &SecretText,
    ) -> Result<Groups, ReturnRefusal> {
        let claim = &self.identity.groups_claim;
        if self.identity.groups_from == GroupsSource::IdToken {
            return Ok(token.groups(claim));
        }
        let subject = token
            .subject()
            .ok_or_else(|| ReturnRefusal::answered(Failure::internal()))?;
        read_user_information(self.calls, &provider.metadata, access_token, subject)
            .await
            .map(|information| information.groups(claim))
            .map_err(|refusal| ReturnRefusal::sign_failed(refusal.as_str()))
    }
}

/// The parameters of the provider's answer in the request target `target`, each decoded once
/// (SGN-3.3, CON-45.1): a parameter absent, repeated or not decodable is absent. Any other
/// parameter is not read.
fn provider_answer(target: &str) -> ProviderAnswer {
    ProviderAnswer {
        state: parameter(target, "state").map(SecretText::new),
        code: parameter(target, "code").map(SecretText::new),
        iss: parameter(target, "iss"),
        error: parameter(target, "error"),
    }
}

/// Whether the return that answered `failure` was refused, and so counted in
/// `ceyx_refusals_without_session_total` (CON-15.9): every failure but one of storage, of the
/// activity log or of the server itself.
fn is_refusal(failure: Failure) -> bool {
    !matches!(
        failure.class(),
        ErrorClass::Unavailable | ErrorClass::Internal
    )
}

/// The refusal of an answer that `failure` ended (SGN-3.5).
fn attempt_refusal(failure: &FinishFailure) -> ReturnRefusal {
    match failure {
        FinishFailure::Refused(reason) => ReturnRefusal::sign_failed(reason.as_str()),
        FinishFailure::Failed(failure) => ReturnRefusal::answered(*failure),
    }
}

/// The refusal of an ID token that failed `refusal` (SGN-3.6): the name of the check.
fn token_refusal(refusal: IdTokenRefusal) -> ReturnRefusal {
    ReturnRefusal::sign_failed(refusal.check().as_str())
}
