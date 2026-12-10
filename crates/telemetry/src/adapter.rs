//! The HTTP client the OTLP exporters are given: it hands each call to the port [`OtlpSender`]
//! with only its address and its body (ADM-6.8).

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use opentelemetry_http::{Bytes, HttpClient, HttpError, Request, Response};

use crate::sender::OtlpSender;

/// The client of the exporters over the port of the OTLP calls.
pub(crate) struct SenderClient(pub(crate) Arc<dyn OtlpSender>);

impl fmt::Debug for SenderClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SenderClient")
    }
}

impl HttpClient for SenderClient {
    /// Sends the address and the body of `request`; every header the exporter or the
    /// environment added is dropped. The answer has the status and an empty body.
    fn send_bytes<'life0, 'async_trait>(
        &'life0 self,
        request: Request<Bytes>,
    ) -> Pin<Box<dyn Future<Output = Result<Response<Bytes>, HttpError>> + Send + 'async_trait>>
    where
        'life0: 'async_trait,
        Self: 'async_trait,
    {
        let address = request.uri().to_string();
        let body = request.into_body().to_vec();
        let call = self.0.send(address, body);
        Box::pin(async move {
            let status = call.await?;
            let response = Response::builder().status(status).body(Bytes::new())?;
            Ok(response)
        })
    }
}
