//! The OTLP calls of telemetry leave through this door (ADM-6.8, PRF-4.14).

use ceyx_telemetry::{OtlpSendFailure, OtlpSendFuture, OtlpSender};

use crate::call::OutboundCall;
use crate::client::HttpClient;
use crate::request::{Method, OutboundRequest};

/// The largest answer of an OTLP destination that is read; the answer is never used further.
const MAXIMUM_ANSWER_BYTES: u64 = 65_536;

impl OtlpSender for HttpClient {
    /// Sends one `POST` with the header `content-type: application/x-protobuf` and `body`, as
    /// [`OutboundCall::TelemetryExport`], and gives the status of the answer, whatever it is.
    ///
    /// # Errors
    ///
    /// The future gives [`OtlpSendFailure`] when the request cannot be built or the call ends
    /// without an answer.
    fn send(&self, address: String, body: Vec<u8>) -> OtlpSendFuture {
        let client = self.clone();
        Box::pin(async move {
            let request = OutboundRequest::new(Method::Post, &address, MAXIMUM_ANSWER_BYTES)
                .and_then(|request| request.with_header("content-type", b"application/x-protobuf"))
                .map_err(|_| OtlpSendFailure)?
                .with_body(body);
            client
                .send(OutboundCall::TelemetryExport, request)
                .await
                .map(|answer| answer.status())
                .map_err(|_| OtlpSendFailure)
        })
    }
}
