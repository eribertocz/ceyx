//! The check of each route (CON-29.2): the anti-forgery header of CON-29.1 for a route of
//! `/api`, and for every other route the check its row of the closed list of CON-29.2 gives.

use ceyx_http_server::{FoundRoute, HttpMethod, Route};

use HttpMethod::{Get, Post};

/// The check a route passes at step 6 of CON-26.8, before its role and its body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RouteCheck {
    /// A route of `/api`: the header of CON-29.1 and the origin of CON-29.3, which the checks
    /// of the server make, then the session or the link of the route.
    AntiForgeryHeader,
    /// `GET /signin`, `GET /signin/return`, `GET /signin/return/{issuer}`: the attempt cookie and
    /// `state` (SGN-3.2, SGN-3.5).
    SignInAttempt,
    /// `POST /backchannel-logout`: the logout token only; never any cookie (SGN-7.2).
    LogoutToken,
    /// `POST /signout`: the session cookie and a same-origin `Origin` header.
    SessionAndOrigin,
    /// Public and read-only; no cookie is read.
    PublicReadOnly,
    /// Static; no session is read and nothing depends on who asks.
    Static,
    /// `GET /pieces/{mount}/…`: the mount address (CON-20.11); no cookie is read.
    MountAddress,
    /// `GET /downloads/{download}`: the one-use address (CON-34.2).
    OneUseAddress,
    /// Every route of `/program/v1`: the bearer token; no cookie is read.
    BearerToken,
}

impl RouteCheck {
    /// Whether the check may read a cookie. The rows of CON-29.2 that read none, and the
    /// static routes, whose answer depends on nobody, never receive one from the door.
    #[must_use]
    pub const fn reads_cookies(self) -> bool {
        match self {
            Self::AntiForgeryHeader
            | Self::SignInAttempt
            | Self::SessionAndOrigin
            | Self::OneUseAddress => true,
            Self::LogoutToken
            | Self::PublicReadOnly
            | Self::Static
            | Self::MountAddress
            | Self::BearerToken => false,
        }
    }
}

/// The start of the paths of the web door (CON-27.1, CON-27.2).
const API_START: &str = "/api/";

/// The start of the paths of the program door (CON-28).
const PROGRAM_START: &str = "/program/v1/";

/// The routes outside `/api` and `/program` (CON-27.3), each with the check of its row of
/// CON-29.2, in the order of that table.
const EXEMPT_ROUTES: [(HttpMethod, &str, RouteCheck); 17] = [
    (Get, "/signin", RouteCheck::SignInAttempt),
    (Get, "/signin/return", RouteCheck::SignInAttempt),
    (Get, "/signin/return/{issuer}", RouteCheck::SignInAttempt),
    (Post, "/backchannel-logout", RouteCheck::LogoutToken),
    (Post, "/signout", RouteCheck::SessionAndOrigin),
    (Get, "/healthz", RouteCheck::PublicReadOnly),
    (Get, "/readyz", RouteCheck::PublicReadOnly),
    (
        Get,
        "/.well-known/oauth-protected-resource",
        RouteCheck::PublicReadOnly,
    ),
    (Get, "/.well-known/ceyx-keys", RouteCheck::PublicReadOnly),
    (Get, "/contracts/{version}/…", RouteCheck::PublicReadOnly),
    (Get, "/tokens/{version}/…", RouteCheck::PublicReadOnly),
    (Get, "/installation", RouteCheck::PublicReadOnly),
    (Get, "/brand/{identity}", RouteCheck::PublicReadOnly),
    (Get, "/public", RouteCheck::Static),
    (Get, "/assets/{file}", RouteCheck::Static),
    (Get, "/pieces/{mount}/…", RouteCheck::MountAddress),
    (Get, "/downloads/{download}", RouteCheck::OneUseAddress),
];

/// The check of the route a request found: a screen path is static; a route of the program
/// door takes the bearer token; a route of `/api` is never exempt; any other route has the
/// check of its row of CON-29.2. `None` for a route outside `/api` and `/program` that the
/// closed list does not name: such a route is never served.
#[must_use]
pub fn route_check(found: &FoundRoute) -> Option<RouteCheck> {
    match found {
        FoundRoute::Screen => Some(RouteCheck::Static),
        FoundRoute::Route(route) => check_of_route(route),
    }
}

/// The check of `route`, a route of the table.
fn check_of_route(route: &Route) -> Option<RouteCheck> {
    let pattern = route.pattern.as_str();
    if pattern.starts_with(PROGRAM_START) {
        return Some(RouteCheck::BearerToken);
    }
    if pattern.starts_with(API_START) {
        return Some(RouteCheck::AntiForgeryHeader);
    }
    EXEMPT_ROUTES
        .iter()
        .find(|(method, exempt, _)| *method == route.method && *exempt == pattern)
        .map(|(_, _, check)| *check)
}
