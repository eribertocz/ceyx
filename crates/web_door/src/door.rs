//! The handler of the web door: it serves the routes that need no other module (the browser
//! application, `ceyx.installation`, the files of the brand) and hands every other route of
//! the table to the handler it was given for it, after the cookies its check never reads are
//! taken away (CON-29.2).

use std::sync::Arc;

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_server::{
    FoundRoute, Handler, HttpMethod, InboundRequest, Reply, ReplyFuture, Route,
};

use crate::application::Application;
use crate::brand::Brand;
use crate::installation::{InstallationValues, installation_bytes, installation_reply};
use crate::route_check::route_check;
use crate::routes::route_table;

/// The header that carries the cookies of a request.
const COOKIE_HEADER: &str = "Cookie";

/// The pattern of the static files of the application (CON-27.3).
const ASSETS_PATTERN: &str = "/assets/{file}";
/// The pattern of `ceyx.installation` (CON-27.3).
const INSTALLATION_PATTERN: &str = "/installation";
/// The pattern of the files of the brand (CON-27.3).
const BRAND_PATTERN: &str = "/brand/{identity}";

/// The patterns of the `GET` routes the door serves itself.
const OWN_PATTERNS: [&str; 3] = [ASSETS_PATTERN, INSTALLATION_PATTERN, BRAND_PATTERN];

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
        if let Some(reply) = self.own_reply(&route, &request.head.target) {
            return ready(reply);
        }
        match self.handler_of(route.method, route.pattern.as_str()) {
            Some(handler) => handler.handle(request),
            None => ready(Reply::failure(Failure::internal())),
        }
    }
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
