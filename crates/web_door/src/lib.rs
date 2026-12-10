//! Web door (8.5, number 33): the routes for the browser, the browser application and the health checks.
//!
//! In 0.1.0 it holds the closed table of routes ([`route_table`], CON-26.5): every route of
//! CON-27 and CON-28 with the version that brings it (CON-26.7). No route is served yet: the
//! checks of `ceyx_http_server` answer each with `CYX_NOT_YET_AVAILABLE`.

mod routes;

pub use routes::route_table;

#[cfg(test)]
mod tests;
