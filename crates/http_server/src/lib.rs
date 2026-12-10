//! HTTP server (8.5, number 12): the door of inbound HTTP: routing, security headers, compression of answers.
//!
//! In 0.1.0 it holds the types of a table of routes ([`RouteTable`], CON-26.5) and the checks
//! every request passes before its route is served, in the order of CON-26.8 ([`check`]): the
//! limits (CON-29.11), the anti-forgery header and the origin (CON-29.1, CON-29.3), the route,
//! the contract version (CON-29.4) and the version of the route (CON-26.7). Each refusal is an
//! [`Answer`] with the error body of CON-30.1. It is a pure function: it listens to nothing,
//! reads no body and logs nothing.

mod answer;
mod check;
mod request;
mod route;
mod table;
mod version;

pub use check::check;
pub use request::{Accepted, AcceptedRoute, Answer, ContractMajor, RequestHead};
pub use route::{HttpMethod, PathPattern, Route};
pub use table::{RouteFound, RouteTable};
pub use version::{CURRENT_VERSION, ReleaseVersion};

#[cfg(test)]
mod tests;
