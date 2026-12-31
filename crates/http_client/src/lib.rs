//! HTTP client (8.5, number 11): the door of every outbound HTTP call.
//!
//! Only this crate imports `hyper`, `hyper-util`, `hyper-rustls` and `rustls` for outbound
//! calls, and `rustls-native-certs` for the authorities of the platform (ENG-1.2). Every call
//! names an [`OutboundCall`], whose time limit is its row of PRF-4:
//! no call can be made without a limit (PRF-4.13). The limit counts on the clock port, from the
//! start of the call to the last byte of its answer (ENG-4.2); only the 2 s of connecting
//! (PRF-4.2) is the connection timer of `hyper`.
//!
//! [`HttpClient::send`] gives a whole answer; [`HttpClient::open`] gives one as it arrives, which
//! also ends when no byte comes for 30 s (PRF-4.5).
//!
//! A client trusts the authorities of the platform and, besides, those of
//! `server.trusted_authorities` ([`HttpClient::trusting`], REL-3.3).
//!
//! [`ProbeClient`] is the client of `ceyx probe`: it asks "ready" and nothing else, whatever the
//! certificate (REL-4.2).
//!
//! The client implements `ceyx_telemetry::OtlpSender`: the calls of OTLP leave through this door
//! as [`OutboundCall::TelemetryExport`] (ADM-6.8, PRF-4.14).

mod answer;
mod body;
mod call;
mod client;
mod open_answer;
mod outcome;
mod probe;
mod request;
mod telemetry_export;
mod trust;

pub use answer::OutboundAnswer;
pub use call::{OutboundCall, ResultTimeLimit};
pub use client::HttpClient;
pub use open_answer::OpenAnswer;
pub use outcome::OutboundFailure;
pub use probe::ProbeClient;
pub use request::{Method, OutboundRequest};
pub use trust::ClientRefusal;

#[cfg(test)]
mod tests;
