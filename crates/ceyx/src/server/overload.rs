//! What the server refuses when it has too much work (ADM-5.4, PRF-6.1 to PRF-6.14): which
//! requests count against its maximums, which are never refused, and the place each one holds
//! while it is answered. The maximums, the order of refusal and the queues are those of Limits.

use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::Clock;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Uuid;
use ceyx_http_server::{FoundRoute, Handler, HttpMethod, InboundRequest, Reply};
use ceyx_limits::{Maximums, PersonQueues, ServerLoad, ServersAlive, WorkClass};
use ceyx_telemetry::{Metrics, RefusedClass};

use super::shared::Shared;

use HttpMethod::{Delete, Get, Patch, Post};

/// How often the people who stopped asking are forgotten: the sliding window of their queries
/// (PRF-6.15).
const FORGET_EVERY: Duration = Duration::from_mins(1);

/// The routes never refused for overload, which do not count against the most requests in progress
/// (PRF-6.12): the return of a sign-in; the check of a session, `GET /me`, by which the browser
/// application knows whether the person is signed in; sign-out, that of another session of the person
/// included; the health checks; and the saves, which until 0.10.0 are the acts on folders, entries
/// and the person.
const NEVER_REFUSED: [(HttpMethod, &str); 13] = [
    (Get, "/signin/return"),
    (Get, "/signin/return/{issuer}"),
    (Get, "/api/v1/me"),
    (Post, "/signout"),
    (Post, "/backchannel-logout"),
    (Delete, "/api/v1/me/sessions/{session}"),
    (Get, "/healthz"),
    (Get, "/readyz"),
    (Post, "/api/v1/folders"),
    (Post, "/api/v1/folders/{folder}/acts"),
    (Post, "/api/v1/entries"),
    (Post, "/api/v1/entries/{entry}/acts"),
    (Patch, "/api/v1/me"),
];

/// The route of the event stream (CON-33).
const EVENT_STREAM: (HttpMethod, &str) = (Get, "/api/v1/events");

/// The route of a panel call (CON-9). Its asks may be of an earlier class, which its handler learns
/// from the body and asks for itself ([`ServerLoad::admit`]).
const PANEL_CALL: (HttpMethod, &str) = (Post, "/api/v1/opens/{open}/panels");

/// How a request counts against the maximums of the server.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Counted {
    /// It does not, and is never refused (PRF-6.12).
    Never,
    /// As a request in progress, of this class when it is of one (PRF-6.2, PRF-6.5).
    AsRequest(Option<WorkClass>),
    /// As a request in progress until it is answered, then as an open event stream (PRF-6.3).
    AsEventStream,
}

/// Whether `route` is that of a panel call, whose answer is written while its asks are answered.
pub(super) fn is_panel_call(route: &FoundRoute) -> bool {
    matches!(route, FoundRoute::Route(route)
        if (route.method, route.pattern.as_str()) == PANEL_CALL)
}

impl Counted {
    /// How a request of `route` counts.
    fn of(route: &FoundRoute) -> Self {
        let FoundRoute::Route(route) = route else {
            return Self::AsRequest(None);
        };
        let row = (route.method, route.pattern.as_str());
        if NEVER_REFUSED.contains(&row) {
            Self::Never
        } else if row == EVENT_STREAM {
            Self::AsEventStream
        } else {
            Self::AsRequest((row == PANEL_CALL).then_some(WorkClass::Panels))
        }
    }
}

/// The reply of `handler` to `request`, which holds its place in `load` until its answer is
/// written; or, over a maximum, `CYX_ADM_OVERLOADED` at once, before anything of the request is
/// read or asked of storage (PRF-6.4).
pub(super) async fn answered_within(
    load: &Arc<ServerLoad>,
    handler: &dyn Handler,
    request: InboundRequest,
) -> Reply {
    let counted = Counted::of(&request.route);
    match counted_reply(load, handler, request, counted).await {
        Ok(reply) => reply,
        Err(refusal) => Reply::failure(refusal),
    }
}

/// The reply of `handler` to `request`, which counts as `counted` in `load`.
///
/// # Errors
///
/// `CYX_ADM_OVERLOADED` over a maximum.
async fn counted_reply(
    load: &Arc<ServerLoad>,
    handler: &dyn Handler,
    request: InboundRequest,
    counted: Counted,
) -> Result<Reply, Failure> {
    match counted {
        Counted::Never => Ok(handler.handle(request).await),
        Counted::AsRequest(class) => {
            let place = load.start_request(class)?;
            Ok(handler.handle(request).await.holding(place))
        }
        Counted::AsEventStream => {
            let place = load.start_request(None)?;
            let stream = load.open_event_stream()?;
            let reply = handler.handle(request).await.holding(stream);
            drop(place);
            Ok(reply)
        }
    }
}

/// The load of a server of `maximums`, which counts in `metrics` the refusals of each class
/// (PRF-6.14).
pub(super) fn server_load(maximums: Maximums, metrics: &Metrics) -> Arc<ServerLoad> {
    let metrics = metrics.clone();
    Arc::new(ServerLoad::new(maximums, move |class| {
        if let Some(class) = RefusedClass::new(class.order()) {
            metrics.request_refused(class);
        }
    }))
}

/// The queues of the queries of each person on `clock`, sized for this server's share among the
/// servers `alive` (PRF-6.15, PRF-6.17), whose length `metrics` records when a query joins
/// (PRF-6.14).
pub(super) fn person_queues(
    clock: &Arc<dyn Clock>,
    alive: &Arc<ServersAlive<Uuid>>,
    metrics: &Metrics,
) -> PersonQueues {
    let (alive, metrics) = (Arc::clone(alive), metrics.clone());
    PersonQueues::new(
        Arc::clone(clock),
        move |now| alive.count(now),
        move |waiting| {
            metrics.person_queue_length(u64::try_from(waiting).unwrap_or(u64::MAX));
        },
    )
}

/// Forgets every minute, until the server stops, the people of `shared` who stopped asking, so that
/// memory returns to where it was once a load ends.
pub(super) async fn forget_idle_people(shared: &Shared) {
    while !shared.is_stopping() {
        shared.pause(FORGET_EVERY).await;
        shared.queues.forget_idle();
    }
}
