//! HTTP server (8.5, number 12): the door of inbound HTTP: routing, security headers, compression of answers.
//!
//! It holds the types of a table of routes ([`RouteTable`], CON-26.5) and the checks every
//! request passes before its route is served, in the order of CON-26.8 ([`check`]): the
//! limits (CON-29.11), the anti-forgery header and the origin (CON-29.1, CON-29.3), the route,
//! the contract version (CON-29.4) and the version of the route (CON-26.7). Each refusal is an
//! [`Answer`] with the error body of CON-30.1.
//!
//! From 0.2.0 it serves (ADM-8.3, CON-26.2): a [`Server`] listens on `server.listen`, serves
//! TLS 1.3 itself (and 1.2 when `server.tls_1_2` allows it) with the `aws-lc-rs` provider,
//! and HTTP/2 or HTTP/1.1 as the client chooses by ALPN. The address of the client is the peer
//! of the connection, or what a trusted proxy states ([`TrustedProxies`]). Each request that
//! passes the checks goes to the [`Handler`], which answers a [`Reply`]; the server writes
//! every header of the answer from it: the request identifier (CON-29.5), the cache directive
//! (CON-29.7), the contract version (CON-29.4), the cookies of ADM-8.5 ([`SetCookie`]) and,
//! on every answer, the seven headers of ADM-8.4 with the policy of ADM-8.9 for its kind
//! ([`ContentPolicy`]). A JSON answer of 1 KiB or more is compressed with gzip when the
//! caller accepts it, and a file is served in the coding it was built with that the caller
//! prefers (ADM-8.12, CON-29.8). Every request is counted in `ceyx_requests_total`,
//! `ceyx_request_duration_seconds` and `ceyx_requests_in_progress` (ADM-6.11). Time and
//! identifiers come from the port Clock and randomness (ENG-4.2).

mod accept;
mod answer;
mod body;
mod check;
mod client_address;
mod cookie;
mod course;
mod download;
mod encoding;
mod event_stream;
mod exchange;
mod finish;
mod frames;
mod handler;
mod reply;
mod request;
mod route;
mod security;
mod served;
mod server;
mod settings;
mod table;
mod tls;
mod version;

pub use body::{BodyLimit, RequestBody};
pub use check::check;
pub use client_address::TrustedProxies;
pub use cookie::{CookieName, CookieValue, SetCookie, request_cookie};
pub use download::{Download, DownloadWork};
pub use encoding::{AcceptedCodings, ContentCoding};
pub use event_stream::{Delivery, EventSender, EventStream};
pub use frames::{FrameSender, Frames};
pub use handler::{FoundRoute, Handler, InboundRequest, ReplyFuture};
pub use reply::{Caching, RedirectAddress, Reply, ReplyBody, StaticFile, Status};
pub use request::{Accepted, AcceptedRoute, Answer, ContractMajor, RequestHead};
pub use route::{HttpMethod, PathPattern, Route};
pub use security::ContentPolicy;
pub use served::ServedConnections;
pub use server::{Server, ServerParts, listen};
pub use settings::ServerSettings;
pub use table::{RouteFound, RouteTable};
pub use tls::TlsVersions;
pub use version::{CURRENT_VERSION, ReleaseVersion};

#[cfg(test)]
mod tests;
