//! The port through which OTLP leaves the server: the door HTTP client implements it (ADM-6.8).

use std::fmt;
use std::future::Future;
use std::pin::Pin;

/// The future of one OTLP call: the status of the answer, or [`OtlpSendFailure`].
pub type OtlpSendFuture = Pin<Box<dyn Future<Output = Result<u16, OtlpSendFailure>> + Send>>;

/// Sends the calls of OTLP (ADM-6.8). Telemetry never reaches the network by itself.
pub trait OtlpSender: Send + Sync {
    /// Sends one `POST` of `body` to `address` with the header
    /// `Content-Type: application/x-protobuf` and no other, within the limit of PRF-4.14.
    ///
    /// # Errors
    ///
    /// The future gives [`OtlpSendFailure`] when the call ended without an answer.
    fn send(&self, address: String, body: Vec<u8>) -> OtlpSendFuture;
}

/// An OTLP call that ended without an answer: not sent, not answered in time or broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OtlpSendFailure;

impl fmt::Display for OtlpSendFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("OtlpSendFailure")
    }
}

impl std::error::Error for OtlpSendFailure {}
