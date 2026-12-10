//! HTTP client (8.5, number 11): the door of every outbound HTTP call.
//!
//! Only this crate imports `hyper`, `hyper-util`, `hyper-rustls` and `rustls` for outbound
//! calls (ENG-1.2). Every call names an [`OutboundCall`], whose time limit is its row of PRF-4:
//! no call can be made without a limit (PRF-4.13). The limit counts on the clock port, from the
//! start of the call to the last byte of its answer (ENG-4.2); only the 2 s of connecting
//! (PRF-4.2) is the connection timer of `hyper`.
//!
//! The client implements `ceyx_telemetry::OtlpSender`: the calls of OTLP leave through this door
//! as [`OutboundCall::TelemetryExport`] (ADM-6.8, PRF-4.14).

mod answer;
mod body;
mod call;
mod client;
mod outcome;
mod request;
mod telemetry_export;

pub use answer::OutboundAnswer;
pub use call::OutboundCall;
pub use client::HttpClient;
pub use outcome::OutboundFailure;
pub use request::{Method, OutboundRequest};

#[cfg(test)]
mod tests;
