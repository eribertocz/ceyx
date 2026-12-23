//! The handlers of `POST /signout` (CON-45.6) and `POST /backchannel-logout` (CON-45.7), over
//! the ports the composition root gives.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use ceyx_activity_log::record::{Act, Door, RecordedAct};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_server::{ContractMajor, Handler, InboundRequest, Reply, ReplyFuture, RequestHead};
use ceyx_sign_in::attempt::{ProviderMetadata, SecretText};
use ceyx_sign_in::sign_out::{
    BackChannelOutcome, SignOutSettings, SignedOut, back_channel_reply, sign_out_reply,
};

use super::form::logout_token_of;
use crate::contract_version::document_version;

/// The future of a port of sign-out.
pub type SignOutFuture<'port, T> = Pin<Box<dyn Future<Output = T> + Send + 'port>>;

/// What `POST /signout` needs of the server, which the composition root gives.
pub trait SignOutPorts: Send + Sync {
    /// Ends the session of the cookie of `head` when it is valid, on every server
    /// (`Sessions::sign_out`, SGN-7.1).
    ///
    /// # Errors
    ///
    /// The failure of storage.
    fn end_session<'port>(
        &'port self,
        head: &'port RequestHead,
    ) -> SignOutFuture<'port, Result<SignedOut, Failure>>;

    /// The discovery document of the provider of the configured issuer `issuer` as last read, or
    /// `None` when discovery fails (CON-45.6).
    fn provider<'port>(
        &'port self,
        issuer: &'port str,
    ) -> SignOutFuture<'port, Option<ProviderMetadata>>;

    /// Records `act`, which has no item step, as done (ROL-7.1, CON-15.4).
    ///
    /// # Errors
    ///
    /// `CYX_ACT_UNAVAILABLE` when the record cannot be written.
    fn record<'port>(&'port self, act: &'port Act) -> SignOutFuture<'port, Result<(), Failure>>;
}

/// What `POST /backchannel-logout` needs of the server, which the composition root gives.
pub trait BackChannelPorts: Send + Sync {
    /// Signs out what the logout token `token` names (`BackChannel::sign_out`, SGN-7.2).
    ///
    /// # Errors
    ///
    /// `CYX_SIGN_TOKEN_INVALID` for a refused token; the failure of storage.
    fn sign_out(&self, token: SecretText)
    -> SignOutFuture<'_, Result<BackChannelOutcome, Failure>>;

    /// Records `act`, which has no item step, as done (ROL-7.1, CON-15.4).
    ///
    /// # Errors
    ///
    /// `CYX_ACT_UNAVAILABLE` when the record cannot be written.
    fn record<'port>(&'port self, act: &'port Act) -> SignOutFuture<'port, Result<(), Failure>>;

    /// Counts one refused logout request in `ceyx_refusals_without_session_total` (CON-15.9).
    fn refused(&self);
}

/// The handler of `POST /signout` (SGN-7.1, CON-45.6).
pub struct SignOutHandler {
    /// The ports of the server.
    ports: Arc<dyn SignOutPorts>,
    /// What the address of the sign-out at the provider of each issuer entry is made of, in the
    /// order of the configuration.
    entries: Vec<SignOutSettings>,
}

impl SignOutHandler {
    /// The handler over `ports`, which sends the person to the sign-out of the provider of their
    /// session, made of its settings among `entries`.
    #[must_use]
    pub fn new(ports: Arc<dyn SignOutPorts>, entries: Vec<SignOutSettings>) -> Self {
        Self { ports, entries }
    }

    /// The entry of the session `signed_out` ended (REL-5.6); without one, the only entry. With
    /// several, a request without a valid session says nothing of an issuer, and gets no address of
    /// one.
    fn entry_of(&self, signed_out: &Result<SignedOut, Failure>) -> Option<&SignOutSettings> {
        match (signed_out, self.entries.as_slice()) {
            (Ok(SignedOut::Ended { person, .. }), entries) => {
                entries.iter().find(|entry| entry.issuer == person.issuer())
            }
            (_, [only]) => Some(only),
            _ => None,
        }
    }

    /// The reply to `request`: `ceyx.sign_out` in the newest contract major, since
    /// `POST /signout` is outside `/api` and names none (CON-29.4). A session ended is recorded
    /// `sign_out` through the browser before the answer (ROL-7.1); when the record cannot be
    /// written, the answer is `CYX_ACT_UNAVAILABLE`, and the session stays ended.
    async fn reply(&self, request: InboundRequest) -> Reply {
        let mut signed_out = self.ports.end_session(&request.head).await;
        if let Ok(SignedOut::Ended { person, .. }) = &signed_out {
            let recorded = match Act::of_person(
                RecordedAct::SignOut,
                person.issuer(),
                person.subject(),
                Door::Browser,
                request.request_id,
            ) {
                Ok(act) => self.ports.record(&act).await,
                Err(failure) => Err(failure),
            };
            if let Err(failure) = recorded {
                signed_out = Err(failure);
            }
        }
        let entry = self.entry_of(&signed_out);
        let provider = match entry {
            Some(settings) => self
                .ports
                .provider(&settings.issuer)
                .await
                .map(|metadata| (metadata, settings)),
            None => None,
        };
        let version = document_version(ContractMajor::NEWEST);
        let provider = provider
            .as_ref()
            .map(|(metadata, settings)| (metadata, *settings));
        sign_out_reply(signed_out, provider, version)
    }
}

impl Handler for SignOutHandler {
    fn handle(&self, request: InboundRequest) -> ReplyFuture<'_> {
        Box::pin(self.reply(request))
    }
}

/// The handler of `POST /backchannel-logout` (SGN-7.2, CON-45.7).
pub struct BackChannelHandler {
    /// The ports of the server.
    ports: Arc<dyn BackChannelPorts>,
}

impl BackChannelHandler {
    /// The handler over `ports`.
    #[must_use]
    pub fn new(ports: Arc<dyn BackChannelPorts>) -> Self {
        Self { ports }
    }

    /// The reply to `request`. A token that ended a session is recorded `sign_out` of its
    /// person through the door `server` before the answer, once per request (CON-15.4); when
    /// the record cannot be written, the answer is `CYX_ACT_UNAVAILABLE`.
    async fn reply(&self, request: InboundRequest) -> Reply {
        let request_id = request.request_id;
        let refused = Failure::new(ErrorCode::SIGN_TOKEN_INVALID);
        let Some(token) = logout_token_of(&request.head, request.body).await else {
            self.ports.refused();
            return Reply::back_channel_failure(refused);
        };
        let outcome = self.ports.sign_out(token).await;
        if outcome.as_ref().err() == Some(&refused) {
            self.ports.refused();
        }
        if let Ok(BackChannelOutcome::Ended {
            person: Some(person),
            ..
        }) = &outcome
        {
            let recorded = match Act::of_person(
                RecordedAct::SignOut,
                person.issuer(),
                person.subject(),
                Door::Server,
                request_id,
            ) {
                Ok(act) => self.ports.record(&act).await,
                Err(failure) => Err(failure),
            };
            if let Err(failure) = recorded {
                return back_channel_reply(&Err(failure));
            }
        }
        back_channel_reply(&outcome)
    }
}

impl Handler for BackChannelHandler {
    fn handle(&self, request: InboundRequest) -> ReplyFuture<'_> {
        Box::pin(self.reply(request))
    }
}
