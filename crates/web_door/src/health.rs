//! The health checks of the server, without sign-in (ADM-6.1): `GET /healthz`, "alive", and
//! `GET /readyz`, "ready". They answer the status code only, with no body and no `Retry-After`:
//! no version, address or name (CON-27.3). "Alive" and "ready" answer 200, "not ready" 503, each
//! not stored by any cache.
//!
//! What "ready" holds is the composition root's: it gives it through [`Readiness`].

use std::sync::Arc;

use ceyx_contracts::error::Failure;
use ceyx_http_server::{
    FoundRoute, Handler, InboundRequest, Reply, ReplyBody, ReplyFuture, Status,
};

/// The pattern of "alive" (CON-27.3).
const ALIVE_PATTERN: &str = "/healthz";

/// The pattern of "ready" (CON-27.3).
const READY_PATTERN: &str = "/readyz";

/// Whether the server is ready (ADM-6.1), which the composition root gives.
pub trait Readiness: Send + Sync {
    /// Whether the server is ready now.
    fn is_ready(&self) -> bool;
}

/// The handler of `GET /healthz` and `GET /readyz`.
pub struct HealthHandler {
    /// Whether the server is ready.
    readiness: Arc<dyn Readiness>,
}

impl HealthHandler {
    /// The handler that answers "ready" as `readiness` says.
    #[must_use]
    pub fn new(readiness: Arc<dyn Readiness>) -> Self {
        Self { readiness }
    }

    /// The reply to `request`: 200 with no body when the process answers, for "alive", and
    /// when it is ready, for "ready"; 503 with no body when it is not ready.
    fn reply(&self, request: &InboundRequest) -> Reply {
        let alive = Reply::new(Status::Ok, ReplyBody::Empty);
        match &request.route {
            FoundRoute::Route(route) if route.pattern.as_str() == ALIVE_PATTERN => alive,
            FoundRoute::Route(route) if route.pattern.as_str() == READY_PATTERN => {
                if self.readiness.is_ready() {
                    alive
                } else {
                    Reply::new(Status::NotReady, ReplyBody::Empty)
                }
            }
            _ => Reply::failure(Failure::internal()),
        }
    }
}

impl Handler for HealthHandler {
    fn handle(&self, request: InboundRequest) -> ReplyFuture<'_> {
        let reply = self.reply(&request);
        Box::pin(std::future::ready(reply))
    }
}
