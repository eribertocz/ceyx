//! One request and its answer: the checks of CON-26.8, the handler, the answer with the
//! headers of ADM-8.4, the request metrics of 0.1.0 (ADM-6.11) and its span (ADM-6.15).

use std::net::IpAddr;
use std::sync::Arc;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant, Randomness, new_identifier};
use ceyx_contracts::error::ErrorClass;
use ceyx_telemetry::{Door, Metrics, Outcome, RequestSpan, RequestTracer};

use crate::answer::{AnswerFrame, CACHE_CONTROL_HEADER};
use crate::body::RequestBody;
use crate::check::check_request;
use crate::client_address::TrustedProxies;
use crate::encoding::AcceptedCodings;
use crate::finish::{finish, secured};
use crate::handler::{FoundRoute, Handler, InboundRequest};
use crate::request::{AcceptedRoute, Answer, RequestHead};
use crate::security::ContentPolicy;
use crate::table::{RouteTable, path_of};
use crate::version::CURRENT_VERSION;

/// The `route` of the metrics of a screen path: the first path of its row of CON-27.3.
const SCREEN_ROUTE: &str = "GET /";

/// The `route` of a request with no route whose method HTTP does not define.
const OTHER_METHOD_ROUTE: &str = "other";

/// The methods of RFC 9110 and `PATCH`: the `route` of a request that found no route.
const KNOWN_METHODS: [&str; 9] = [
    "GET", "HEAD", "POST", "PUT", "DELETE", "CONNECT", "OPTIONS", "TRACE", "PATCH",
];

/// The header of the version of the server that answered (ADM-11.2).
const VERSION_HEADER: &str = "Ceyx-Version";

/// The path every answer of which carries the version of the server (ADM-11.2).
const API_PATH: &str = "/api";

/// The status of the answer when no request identifier can be made.
const INTERNAL_STATUS: u16 = 500;

/// What every request of a server shares.
pub(crate) struct Exchange {
    /// The closed table of routes (CON-26.5).
    pub(crate) table: RouteTable,
    /// The handler of the requests that pass the checks.
    pub(crate) handler: Arc<dyn Handler>,
    /// The clock of the durations and of the request identifiers (ENG-4.2).
    pub(crate) clock: Arc<dyn Clock>,
    /// The randomness of the request identifiers (ENG-4.2).
    pub(crate) randomness: Arc<dyn Randomness>,
    /// The request metrics (ADM-6.11).
    pub(crate) metrics: Metrics,
    /// The tracer of the span of each request (ADM-6.15).
    pub(crate) tracer: RequestTracer,
    /// The origin of `server.address` (CON-29.3).
    pub(crate) own_origin: String,
    /// The proxies trusted for the address of the client (ADM-8.3).
    pub(crate) trusted_proxies: TrustedProxies,
}

/// One request as the metrics and its span tell it (ADM-6.11, ADM-6.15), told when it is dropped:
/// also a request whose handler broke, which is `internal`.
struct Observed<'exchange> {
    /// Where it is told.
    exchange: &'exchange Exchange,
    /// When it came.
    started: MonotonicInstant,
    /// Its door.
    door: Door,
    /// Its route, or its method while no route is found.
    route: &'static str,
    /// Its outcome: until it is answered, that of a handler that broke.
    outcome: Outcome,
    /// Its span, once its identifier is made.
    span: Option<RequestSpan>,
}

impl Drop for Observed<'_> {
    fn drop(&mut self) {
        let Exchange { clock, metrics, .. } = self.exchange;
        let seconds = clock
            .monotonic()
            .duration_since(self.started)
            .map_or(0.0, |elapsed| elapsed.as_secs_f64());
        metrics.request_done(self.door, self.route, self.outcome, seconds);
        if let Some(span) = self.span.take() {
            span.end(self.outcome);
        }
    }
}

impl Exchange {
    /// The answer to the request `head` with `body` from the peer `peer`, counted in the
    /// metrics and traced.
    pub(crate) async fn answer(
        &self,
        head: RequestHead,
        body: RequestBody,
        peer: IpAddr,
    ) -> Answer {
        let in_progress = self.metrics.request_started();
        let mut observed = Observed {
            exchange: self,
            started: self.clock.monotonic(),
            door: door_of(path_of(&head.target)),
            route: unmatched_route(&head.method),
            outcome: Outcome::Error(ErrorClass::Internal),
            span: None,
        };
        let under_api = is_api_path(path_of(&head.target));
        let mut answer = self.respond(head, body, peer, &mut observed).await;
        if under_api || observed.route == SCREEN_ROUTE {
            answer
                .headers
                .push((VERSION_HEADER.to_owned(), CURRENT_VERSION.to_string()));
        }
        // A download or a panel call is a request in progress until it is written; an event stream is counted on
        // its own (PRF-6.14).
        if let (Some(_), Some(stream)) = (&answer.work, &mut answer.stream) {
            stream.hold(in_progress);
        }
        answer
    }

    /// The answer to the request, what it is counted with left in `observed`.
    async fn respond(
        &self,
        head: RequestHead,
        body: RequestBody,
        peer: IpAddr,
        observed: &mut Observed<'_>,
    ) -> Answer {
        let Ok(request_id) = new_identifier(self.clock.as_ref(), self.randomness.as_ref()) else {
            return internal_answer();
        };
        let checked = check_request(&self.table, &head, &self.own_origin, request_id);
        observed.route = match checked.as_ref().map(|accepted| &accepted.route) {
            Ok(AcceptedRoute::Route(route)) => route.label(),
            Ok(AcceptedRoute::Screen) => SCREEN_ROUTE,
            Err(_) => observed.route,
        };
        let tracer = &self.tracer;
        let span = tracer.start_request(observed.route, request_id, observed.door);
        let span = observed.span.insert(span);
        let accepted = match checked {
            Ok(accepted) => accepted,
            Err(refusal) => {
                observed.outcome = Outcome::Error(refusal.class);
                return secured(refusal.answer, ContentPolicy::Application);
            }
        };
        let route = match accepted.route {
            AcceptedRoute::Route(route) => FoundRoute::Route(route.clone()),
            AcceptedRoute::Screen => FoundRoute::Screen,
        };
        let frame = AnswerFrame {
            request_id,
            under_contract: accepted.contract_major.is_some(),
        };
        let codings = AcceptedCodings::of(&head);
        let request = InboundRequest {
            request_id,
            client_address: self.trusted_proxies.client_address(peer, &head),
            route,
            contract_major: accepted.contract_major,
            head,
            body,
        };
        let reply = span.run(self.handler.handle(request)).await;
        let (answer, outcome) = finish(reply, frame, codings);
        observed.outcome = outcome;
        answer
    }
}

/// The door of a request to `path` (ADM-6.11): `program` under `/program`, `host` under
/// `/pieces`, `public` for the public page and the routes of a public link, `web` for every
/// other path.
pub(crate) fn door_of(path: &str) -> Door {
    let under = |segment: &str| {
        path.strip_prefix(segment)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    };
    if under("/program") {
        Door::Program
    } else if under("/pieces") {
        Door::Host
    } else if under("/public") || under("/api/v1/public") {
        Door::Public
    } else {
        Door::Web
    }
}

/// The `route` of a request with the method `method` that found no route: the method, when
/// it is one HTTP defines, else `other`, so that a caller cannot make new labels.
pub(crate) fn unmatched_route(method: &str) -> &'static str {
    KNOWN_METHODS
        .into_iter()
        .find(|known| *known == method)
        .unwrap_or(OTHER_METHOD_ROUTE)
}

/// The answer of an unexpected failure that has no request identifier: 500 with no body.
pub(crate) fn internal_answer() -> Answer {
    let answer = Answer {
        status: INTERNAL_STATUS,
        headers: vec![(CACHE_CONTROL_HEADER.to_owned(), "no-store".to_owned())],
        body: Vec::new(),
        stream: None,
        work: None,
    };
    secured(answer, ContentPolicy::Application)
}

/// Whether `path` is `/api` or under it: its answers carry the version of the server, also when
/// they fail (ADM-11.2).
fn is_api_path(path: &str) -> bool {
    path.strip_prefix(API_PATH)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}
