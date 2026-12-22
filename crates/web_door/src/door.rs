//! The handler of the web door: it serves the routes that need no other module (the browser
//! application, `ceyx.installation`, the files of the brand, the published contracts and tokens
//! and the key set) and hands every other route of the table to the handler it was given for
//! it, after the cookies its check never reads are taken away (CON-29.2). With a limit, a
//! request under `/api` is first checked by its session and counted toward the requests of its
//! person (CON-26.8 step 6, ADM-5.6).

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use ceyx_clock_and_randomness::Clock;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::Uuid;
use ceyx_http_server::{
    FoundRoute, Handler, HttpMethod, InboundRequest, Reply, ReplyFuture, RequestHead, Route,
};
use ceyx_limits::{RequestLimiter, Requester, ServersAlive};
use ceyx_storage::store::ObjectStore;
use ceyx_telemetry::{Door, Metrics};

use crate::application::Application;
use crate::brand::Brand;
use crate::installation::{InstallationValues, installation_bytes, installation_reply};
use crate::published::{KeySet, contracts_reply, tokens_reply};
use crate::route_check::{RouteCheck, route_check};
use crate::routes::route_table;

/// The header that carries the cookies of a request.
const COOKIE_HEADER: &str = "Cookie";

/// The pattern of the static files of the application (CON-27.3).
const ASSETS_PATTERN: &str = "/assets/{file}";
/// The pattern of `ceyx.installation` (CON-27.3).
const INSTALLATION_PATTERN: &str = "/installation";
/// The pattern of the files of the brand (CON-27.3).
const BRAND_PATTERN: &str = "/brand/{identity}";
/// The pattern of the published contracts (CON-27.4).
const CONTRACTS_PATTERN: &str = "/contracts/{version}/…";
/// The pattern of the published tokens (CON-27.4).
const TOKENS_PATTERN: &str = "/tokens/{version}/…";
/// The pattern of the key set (CON-27.3, SGN-11.1).
const KEYS_PATTERN: &str = "/.well-known/ceyx-keys";

/// The patterns of the `GET` routes the door serves itself.
const OWN_PATTERNS: [&str; 6] = [
    ASSETS_PATTERN,
    INSTALLATION_PATTERN,
    BRAND_PATTERN,
    CONTRACTS_PATTERN,
    TOKENS_PATTERN,
    KEYS_PATTERN,
];

/// The start of the routes of a public link, which have their own limits (CON-27.2,
/// CON-18.12).
const PUBLIC_START: &str = "/api/v1/public/";

/// The future of the check of a session.
pub type GateFuture<'request> =
    Pin<Box<dyn Future<Output = Result<Requester, Failure>> + Send + 'request>>;

/// The check of the session of a request under `/api` (SGN-4.5), made once at step 6 of
/// CON-26.8, before the request is counted (ADM-5.6).
pub trait RequestGate: Send + Sync {
    /// The person whose session `head` carries, once that session is accepted.
    ///
    /// # Errors
    ///
    /// The refusal of the session: `not_signed_in` without a valid session, or the failure of
    /// what holds the sessions.
    fn accept<'request>(&'request self, head: &'request RequestHead) -> GateFuture<'request>;
}

/// What the door needs to count the requests of each person (ADM-5.1, ADM-5.3, ADM-5.6).
pub struct DoorLimit {
    /// The check of the session.
    pub gate: Arc<dyn RequestGate>,
    /// The counts of this server.
    pub limiter: Arc<RequestLimiter>,
    /// The servers alive, whose number gives this server's share (STO-7.5).
    pub alive: Arc<ServersAlive<Uuid>>,
    /// The clock port (ENG-4.2).
    pub clock: Arc<dyn Clock>,
    /// The metrics, where a request over the limit is counted (ADM-6.4).
    pub metrics: Metrics,
}

impl DoorLimit {
    /// The check of the session of `head`, then the count of the request of its person: the
    /// refusal of either, or `None` when the request goes on.
    async fn refusal(&self, head: &RequestHead) -> Option<Failure> {
        let requester = match self.gate.accept(head).await {
            Ok(requester) => requester,
            Err(failure) => return Some(failure),
        };
        let now = self.clock.monotonic();
        let alive = self.alive.count(now);
        let refused = self.limiter.count(&requester, now, alive).err()?;
        self.metrics.request_over_limit(Door::Web);
        Some(refused)
    }
}

/// Whether a request of `route`, whose check is `check`, is counted toward the requests of its
/// person: every route under `/api` but those of a public link (ADM-5.6).
fn is_counted(check: RouteCheck, route: &Route) -> bool {
    check == RouteCheck::AntiForgeryHeader && !route.pattern.as_str().starts_with(PUBLIC_START)
}

/// The handler another module gives for one route of the table.
struct RouteHandler {
    /// The method of the route.
    method: HttpMethod,
    /// The pattern of the route, as the table writes it.
    pattern: &'static str,
    /// The handler of the route.
    handler: Arc<dyn Handler>,
}

/// The web door: one handler for every route of the table ([`route_table`]).
pub struct WebDoor {
    /// The browser application.
    application: Application,
    /// The brand of the company.
    brand: Brand,
    /// The document `ceyx.installation`, in canonical form.
    installation: Vec<u8>,
    /// The handlers of the routes other modules serve.
    handlers: Vec<RouteHandler>,
    /// The key set (SGN-11.1).
    key_set: KeySet,
    /// The limit of requests, when the door counts them (ADM-5.1).
    limit: Option<DoorLimit>,
    /// The store the hashed files of the other versions are read from (ADM-11.1).
    bundles: Option<&'static dyn ObjectStore>,
}

impl WebDoor {
    /// The door that serves `application`, the files of `brand` and the document
    /// `ceyx.installation` of `values` and `brand`. Development mode changes that document
    /// and nothing else: no route and no check depends on it (SGN-1.5).
    #[must_use]
    pub fn new(application: Application, brand: Brand, values: &InstallationValues) -> Self {
        let installation = installation_bytes(values, &brand);
        Self {
            application,
            brand,
            installation,
            handlers: Vec::new(),
            key_set: KeySet::default(),
            limit: None,
            bundles: None,
        }
    }

    /// The same door, serving a hashed file of another version stored in `store` when the
    /// executable does not hold it (ADM-11.1).
    #[must_use]
    pub fn with_bundles(self, store: &'static dyn ObjectStore) -> Self {
        Self {
            bundles: Some(store),
            ..self
        }
    }

    /// The same door, publishing `key_set` at `/.well-known/ceyx-keys` (SGN-11.1).
    #[must_use]
    pub fn with_key_set(self, key_set: KeySet) -> Self {
        Self { key_set, ..self }
    }

    /// The same door, checking the session of each request under `/api` and counting it
    /// toward the requests of its person by `limit` (CON-26.8 step 6, ADM-5.6).
    #[must_use]
    pub fn with_limit(self, limit: DoorLimit) -> Self {
        Self {
            limit: Some(limit),
            ..self
        }
    }

    /// The same door, handing the route `method pattern` to `handler`.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when the table has no such route, when the door serves it itself, or
    /// when the route already has a handler.
    pub fn with_handler(
        mut self,
        method: HttpMethod,
        pattern: &'static str,
        handler: Arc<dyn Handler>,
    ) -> Result<Self, Failure> {
        let in_table = route_table()?
            .routes()
            .iter()
            .any(|route| route.method == method && route.pattern.as_str() == pattern);
        let own = method == HttpMethod::Get && OWN_PATTERNS.contains(&pattern);
        if !in_table || own || self.handler_of(method, pattern).is_some() {
            return Err(Failure::internal());
        }
        self.handlers.push(RouteHandler {
            method,
            pattern,
            handler,
        });
        Ok(self)
    }

    /// The handler given for the route `method pattern`.
    fn handler_of(&self, method: HttpMethod, pattern: &str) -> Option<&Arc<dyn Handler>> {
        self.handlers
            .iter()
            .find(|entry| entry.method == method && entry.pattern == pattern)
            .map(|entry| &entry.handler)
    }

    /// The answer of a route the door serves itself, or `None` for a route of another module.
    fn own_reply(&self, route: &Route, target: &str) -> Option<Reply> {
        if route.method != HttpMethod::Get {
            return None;
        }
        match route.pattern.as_str() {
            ASSETS_PATTERN => Some(
                self.application
                    .asset(last_segment(target))
                    .unwrap_or_else(file_not_found),
            ),
            INSTALLATION_PATTERN => Some(installation_reply(self.installation.clone())),
            BRAND_PATTERN => Some(
                self.brand
                    .file(last_segment(target))
                    .unwrap_or_else(file_not_found),
            ),
            CONTRACTS_PATTERN => Some(contracts_reply(target)),
            TOKENS_PATTERN => Some(tokens_reply(target)),
            KEYS_PATTERN => Some(self.key_set.reply()),
            _ => None,
        }
    }
}

impl Handler for WebDoor {
    fn handle(&self, mut request: InboundRequest) -> ReplyFuture<'_> {
        let Some(check) = route_check(&request.route) else {
            return ready(Reply::failure(Failure::internal()));
        };
        if !check.reads_cookies() {
            request
                .head
                .headers
                .retain(|(name, _)| !name.eq_ignore_ascii_case(COOKIE_HEADER));
        }
        let route = match &request.route {
            FoundRoute::Screen => return ready(self.application.entry()),
            FoundRoute::Route(route) => route.clone(),
        };
        if let Some(store) = self
            .bundles
            .filter(|_| is_other_asset(&self.application, &route, &request.head.target))
        {
            let name = last_segment(&request.head.target).to_owned();
            return Box::pin(async move {
                match self.application.other_asset(store, &name).await {
                    Ok(Some(reply)) => reply,
                    Ok(None) => file_not_found(),
                    Err(failure) => Reply::failure(failure),
                }
            });
        }
        if let Some(reply) = self.own_reply(&route, &request.head.target) {
            return ready(reply);
        }
        let Some(handler) = self.handler_of(route.method, route.pattern.as_str()) else {
            return ready(Reply::failure(Failure::internal()));
        };
        let Some(limit) = self.limit.as_ref().filter(|_| is_counted(check, &route)) else {
            return handler.handle(request);
        };
        Box::pin(async move {
            match limit.refusal(&request.head).await {
                Some(refusal) => Reply::failure(refusal),
                None => handler.handle(request).await,
            }
        })
    }
}

/// Whether `route` asks a hashed file of `target` that `application` does not build itself
/// (ADM-11.1).
fn is_other_asset(application: &Application, route: &Route, target: &str) -> bool {
    route.method == HttpMethod::Get
        && route.pattern.as_str() == ASSETS_PATTERN
        && application.asset(last_segment(target)).is_none()
}

/// The future of a reply that is already known.
fn ready<'handler>(reply: Reply) -> ReplyFuture<'handler> {
    Box::pin(std::future::ready(reply))
}

/// The last segment of the path of `target`: what follows its last `/`, before any `?`.
fn last_segment(target: &str) -> &str {
    let path = target.split_once('?').map_or(target, |(path, _)| path);
    path.rsplit_once('/').map_or(path, |(_, segment)| segment)
}

/// The answer for a file that does not exist under a route that does: 404 (CON-43.3), the
/// same as for a route that does not exist (CON-30.5).
fn file_not_found() -> Reply {
    Reply::failure(Failure::new(ErrorCode::HTTP_ROUTE_NOT_FOUND))
}
