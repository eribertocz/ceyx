//! The handlers of the routes other modules serve, over the state the server shares: sign-in
//! and the person, built for each request around the feed it holds, and the ports of
//! capabilities, the event stream and sign-out (SGN-3, SGN-4.5, SGN-7, CON-12, CON-19, CON-33),
//! with sign-in, sign-out and ended sessions recorded (ROL-7.1) and the refusals without a
//! session counted (CON-15.9); and the check of the session the door makes once, before it
//! counts a request toward the requests of its person (ADM-5.6).

use ceyx_activity_log::record::{Act, Ended};
use ceyx_contracts::error::{ErrorClass, ErrorCode, Failure};
use ceyx_http_server::{
    FoundRoute, Handler, HttpMethod, InboundRequest, Reply, ReplyFuture, RequestHead,
};
use ceyx_index::library::TextNameForm;
use ceyx_limits::{PersonKey, Requester};
use ceyx_sign_in::attempt::{ProviderMetadata, SecretText};
use ceyx_sign_in::id_token::{LogoutTokenExpectations, stated_issuer};
use ceyx_sign_in::session::ValidSession;
use ceyx_sign_in::sign_out::{BackChannel, BackChannelOutcome, SignedOut};
use ceyx_web_door::capabilities::{RoleFuture, RoleOfRequest};
use ceyx_web_door::events::{StreamSession, StreamSessionFuture};
use ceyx_web_door::me::MeRoutes;
use ceyx_web_door::sign_in::SignInRoutes;
use ceyx_web_door::sign_out::{BackChannelPorts, SignOutFuture, SignOutPorts};
use ceyx_web_door::{GateFuture, RequestGate};

use super::library_routes::{admin_reply, library_reply};
use super::renewing::track;
use super::shared::{Shared, feed_left};

/// Which routes a [`FeedRoutes`] serves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FeedRoutesKind {
    /// `GET /signin` and the return address of every issuer entry (SGN-3, REL-5.5).
    SignIn,
    /// `GET` and `PATCH /me`, `GET /me/sessions` and `DELETE /me/sessions/{session}` (CON-19).
    Person,
    /// The routes of folders, entries, lists and search (CON-27.1, CON-62 to CON-66).
    Library,
    /// The routes under `/admin` (CON-67.1).
    Administration,
}

/// The handler of the routes whose handler borrows the feed of the server for one request.
pub(crate) struct FeedRoutes {
    /// What the server shares.
    pub(crate) shared: &'static Shared,
    /// The ports the routes ask.
    pub(crate) ports: &'static ServerPorts,
    /// Which routes it serves.
    pub(crate) kind: FeedRoutesKind,
}

impl FeedRoutes {
    /// The reply to `request`, the feed held while it runs; `CYX_STO_UNAVAILABLE` once the
    /// server wrote "leaving".
    async fn reply(&self, request: InboundRequest) -> Reply {
        let shared = self.shared;
        let kept = shared.feed.read().await;
        let Some(feed) = *kept else {
            return Reply::failure(feed_left());
        };
        match self.kind {
            FeedRoutesKind::SignIn => {
                let routes = SignInRoutes {
                    store: shared.store,
                    keys: &shared.values.keys,
                    clock: shared.clock,
                    randomness: shared.randomness,
                    server: shared.server.clone(),
                    calls: shared.calls.as_ref(),
                    entries: &shared.values.entries,
                    limits: &shared.values.limits,
                    accipiter: shared.viewing.tokens(),
                    grants: &shared.grants,
                    index: &shared.index,
                    feed,
                    memory: &shared.memory,
                    session_limits: shared.values.session_limits,
                    issuers: &shared.values.issuers,
                    recorder: &shared.recorder,
                    refusals: &shared.metrics,
                };
                routes.handle(request).await
            }
            FeedRoutesKind::Person => {
                // Its routes take the sessions held by themselves.
                drop(shared.held_sessions().await);
                person_reply(shared, feed, request).await
            }
            FeedRoutesKind::Library => library_reply(self.ports, feed, request).await,
            FeedRoutesKind::Administration => admin_reply(self.ports, feed, request).await,
        }
    }
}

/// The reply of the routes of the person to `request`, over the feed `feed` (CON-27.1).
async fn person_reply(
    shared: &'static Shared,
    feed: &tokio::sync::Mutex<ceyx_storage::feed::FeedWriter<'static>>,
    request: InboundRequest,
) -> Reply {
    let Ok(forms) = TextNameForm::new() else {
        return Reply::failure(Failure::internal());
    };
    let routes = MeRoutes {
        store: shared.store,
        keys: &shared.values.keys,
        clock: shared.clock,
        randomness: shared.randomness,
        server: shared.server.clone(),
        index: &shared.index,
        feed,
        memory: &shared.memory,
        session_limits: shared.values.session_limits,
        issuers: &shared.values.issuers,
        forms: &forms,
        kept: shared.library.index.kept_tree(),
        roles: &shared.grants,
    };
    if is_session_ending(&request) {
        return routes
            .end_session_recorded(&request.head, request.request_id, &shared.recorder)
            .await;
    }
    routes.handle(request).await
}

/// Whether `request` is `DELETE /me/sessions/{session}`, whose act is recorded (ROL-7.1).
fn is_session_ending(request: &InboundRequest) -> bool {
    matches!(&request.route, FoundRoute::Route(route)
        if route.method == HttpMethod::Delete && route.pattern.as_str().ends_with("/{session}"))
}

impl Handler for FeedRoutes {
    fn handle(&self, request: InboundRequest) -> ReplyFuture<'_> {
        Box::pin(self.reply(request))
    }
}

/// The ports of the server that capabilities, the event stream and sign-out ask for.
pub(crate) struct ServerPorts(pub(crate) &'static Shared);

/// The valid session of `head` (SGN-4.5), the feed and the sessions in memory held while it is
/// found; from then on this server keeps its access token renewed (SGN-5.3). While the server is
/// read-only, the event streams of the session learn its last use from here, for no step tells
/// them (ADM-6.6).
///
/// # Errors
///
/// `not_signed_in` without a valid session; `CYX_STO_UNAVAILABLE` once the server wrote
/// "leaving"; the failure of storage.
pub(super) async fn valid_session(
    shared: &Shared,
    head: &RequestHead,
) -> Result<ValidSession, Failure> {
    let kept = shared.feed.read().await;
    let mut feed = kept.as_ref().ok_or_else(feed_left)?.lock().await;
    let mut memory = shared.held_sessions().await;
    let session = shared
        .sessions()
        .of_request(&mut feed, &mut memory, head)
        .await
        .inspect_err(|failure| {
            if failure.class() == ErrorClass::NotSignedIn {
                shared.metrics.refusal_without_session();
            }
        })?;
    track(shared, head, &session);
    if shared.proving.is_read_only() {
        let last_used = session.record().last_used;
        shared.streams.used(&session.sequence()?, last_used)?;
    }
    Ok(session)
}

impl RequestGate for ServerPorts {
    fn accept<'request>(&'request self, head: &'request RequestHead) -> GateFuture<'request> {
        Box::pin(async move {
            let session = valid_session(self.0, head).await?;
            let person = &session.record().entry.person;
            Ok(Requester::Person(PersonKey::new(
                person.issuer(),
                person.subject(),
            )))
        })
    }
}

impl RoleOfRequest for ServerPorts {
    fn role_of<'request>(&'request self, head: &'request RequestHead) -> RoleFuture<'request> {
        Box::pin(async move { Ok(valid_session(self.0, head).await?.record().role) })
    }
}

impl StreamSession for ServerPorts {
    fn sequence<'request>(
        &'request self,
        head: &'request RequestHead,
    ) -> StreamSessionFuture<'request> {
        Box::pin(async move { valid_session(self.0, head).await?.sequence() })
    }
}

impl SignOutPorts for ServerPorts {
    fn end_session<'port>(
        &'port self,
        head: &'port RequestHead,
    ) -> SignOutFuture<'port, Result<SignedOut, Failure>> {
        Box::pin(async move {
            let shared = self.0;
            let kept = shared.feed.read().await;
            let mut feed = kept.as_ref().ok_or_else(feed_left)?.lock().await;
            let mut memory = shared.held_sessions().await;
            shared
                .sessions()
                .sign_out(&mut feed, &mut memory, head)
                .await
        })
    }

    fn provider<'port>(
        &'port self,
        issuer: &'port str,
    ) -> SignOutFuture<'port, Option<ProviderMetadata>> {
        Box::pin(async move {
            let index = self.0.entry_of(issuer)?;
            self.0.refresh_issuer(index).await.ok()?.metadata().await
        })
    }

    fn record<'port>(&'port self, act: &'port Act) -> SignOutFuture<'port, Result<(), Failure>> {
        Box::pin(self.0.recorder.ended(act, Ended::Done))
    }
}

impl BackChannelPorts for ServerPorts {
    /// The entry whose issuer the token states is picked before anything else, and nothing is asked
    /// of any provider for a token of none (REL-5.6).
    fn sign_out(
        &self,
        token: SecretText,
    ) -> SignOutFuture<'_, Result<BackChannelOutcome, Failure>> {
        Box::pin(async move {
            let shared = self.0;
            let kept = shared.feed.read().await;
            let feed = kept.as_ref().ok_or_else(feed_left)?;
            let refused = || Failure::new(ErrorCode::SIGN_TOKEN_INVALID);
            let index = stated_issuer(&token)
                .and_then(|issuer| shared.entry_of(&issuer))
                .ok_or_else(refused)?;
            let entry = shared.values.entries.get(index).ok_or_else(refused)?;
            let issuer = shared.refresh_issuer(index).await?.held().await;
            let read = issuer.as_ref().ok_or_else(Failure::internal)?;
            let identity = &entry.identity;
            let back_channel = BackChannel {
                sessions: shared.sessions(),
                seen: &shared.seen,
                expectations: LogoutTokenExpectations {
                    issuer: &identity.issuer,
                    client_id: identity.client.client_id(),
                    algorithms: &identity.algorithms,
                    keys: read.keys.set(),
                    now: shared.clock.wall_time(),
                },
            };
            let mut feed = feed.lock().await;
            let mut memory = shared.held_sessions().await;
            back_channel.sign_out(&mut feed, &mut memory, &token).await
        })
    }

    fn record<'port>(&'port self, act: &'port Act) -> SignOutFuture<'port, Result<(), Failure>> {
        Box::pin(self.0.recorder.ended(act, Ended::Done))
    }

    fn refused(&self) {
        self.0.metrics.refusal_without_session();
    }
}
