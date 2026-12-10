//! The closed table of routes and how a request finds its route (CON-26.5, CON-27.3).

use ceyx_contracts::error::Failure;

use crate::route::{HttpMethod, Route};
use crate::version::ReleaseVersion;

/// The first segments of the paths that are never a screen: those of `/api`, `/program` and
/// of the routes of CON-27.3 (CON-27.3, first row).
const NOT_SCREENS: [&str; 14] = [
    "api",
    "program",
    "assets",
    "public",
    "signin",
    "signout",
    "backchannel-logout",
    "healthz",
    "readyz",
    ".well-known",
    "contracts",
    "tokens",
    "pieces",
    "downloads",
];

/// What a request finds in the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteFound<'table> {
    /// A route of the table.
    Route(&'table Route),
    /// A screen path: the entry document of the browser application (CON-27.3).
    Screen,
    /// Neither: an unknown path, or a known path with another method (CON-26.5).
    NotFound,
}

/// The closed list of routes (CON-26.5), and the version from which screens are served.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteTable {
    /// The routes, in the order they are tried.
    routes: Vec<Route>,
    /// The version that serves the entry document on the screen paths.
    screens_from: ReleaseVersion,
}

impl RouteTable {
    /// The table of `routes`, tried in their order, whose screens are served from
    /// `screens_from`.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when two routes have the same method and the same pattern.
    pub fn new(routes: Vec<Route>, screens_from: ReleaseVersion) -> Result<Self, Failure> {
        for (index, route) in routes.iter().enumerate() {
            let repeated = routes.iter().skip(index + 1).any(|other| {
                other.method == route.method && other.pattern.as_str() == route.pattern.as_str()
            });
            if repeated {
                return Err(Failure::internal());
            }
        }
        Ok(Self {
            routes,
            screens_from,
        })
    }

    /// The routes, in table order.
    #[must_use]
    pub fn routes(&self) -> &[Route] {
        &self.routes
    }

    /// The version that serves the entry document on the screen paths.
    #[must_use]
    pub const fn screens_from(&self) -> ReleaseVersion {
        self.screens_from
    }

    /// What `method_text path` finds: the first route, in table order, whose pattern matches
    /// the path and whose method is the request's; else a screen for a `GET` whose first
    /// segment is not one of `/api`, `/program` or the routes outside `/api`; else nothing.
    /// The query (`?` and what follows) is not part of the path; nothing is decoded.
    #[must_use]
    pub fn find(&self, method_text: &str, path: &str) -> RouteFound<'_> {
        let Some(method) = HttpMethod::parse(method_text) else {
            return RouteFound::NotFound;
        };
        let Some(segments) = path_segments(path) else {
            return RouteFound::NotFound;
        };
        let found = self
            .routes
            .iter()
            .find(|route| route.method == method && route.pattern.matches(&segments));
        match found {
            Some(route) => RouteFound::Route(route),
            None if method == HttpMethod::Get && is_screen(&segments) => RouteFound::Screen,
            None => RouteFound::NotFound,
        }
    }
}

/// The path of `target`: what comes before its first `?`.
pub(crate) fn path_of(target: &str) -> &str {
    target.split_once('?').map_or(target, |(path, _)| path)
}

/// The segments of the path of `target` after its first `/`; none for `/`, and `None` when
/// the path does not start with `/`.
fn path_segments(target: &str) -> Option<Vec<&str>> {
    let rest = path_of(target).strip_prefix('/')?;
    if rest.is_empty() {
        return Some(Vec::new());
    }
    Some(rest.split('/').collect())
}

/// Whether a `GET` of the path `segments` is a screen (CON-27.3).
fn is_screen(segments: &[&str]) -> bool {
    segments
        .first()
        .is_none_or(|first| !NOT_SCREENS.contains(first))
}
