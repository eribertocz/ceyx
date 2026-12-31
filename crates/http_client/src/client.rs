//! The client: sends a request and reads its whole answer within the limit of its call.

use std::future::poll_fn;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, TimeLimitExpired, within};
use ceyx_configuration::TrustedAuthorities;
use ceyx_contracts::error::Failure;
use hyper::Request;
use hyper::body::{Body, Incoming};
use hyper_rustls::{HttpsConnector, HttpsConnectorBuilder};
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::TokioExecutor;
use rustls::ClientConfig;

use crate::answer::{Headers, OutboundAnswer};
use crate::body::RequestBody;
use crate::call::OutboundCall;
use crate::open_answer::{OpenAnswer, Reading, before};
use crate::outcome::OutboundFailure;
use crate::request::OutboundRequest;
use crate::trust::{ClientRefusal, tls_settings};

/// The limit of connecting to any neighbor (PRF-4.2): the connection timer of `hyper`, which
/// ENG-4.2 exempts; it counts within the limit of the call.
const CONNECT_LIMIT: Duration = Duration::from_secs(2);

/// The client of every outbound HTTP call. It follows no redirect and retries nothing.
#[derive(Clone)]
pub struct HttpClient {
    /// The clock the limits of the calls count on.
    clock: Arc<dyn Clock>,
    /// The client of `hyper`, over TLS with the authorities it trusts or plain HTTP.
    client: Client<HttpsConnector<HttpConnector>, RequestBody>,
}

impl HttpClient {
    /// A client whose calls count their limits on `clock`, which trusts the authorities of the
    /// platform only.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when the platform has no authority.
    pub fn new(clock: Arc<dyn Clock>) -> Result<HttpClient, Failure> {
        Self::trusting(clock, &TrustedAuthorities::default()).map_err(|_| Failure::internal())
    }

    /// A client whose calls count their limits on `clock`, which trusts the authorities of the
    /// platform and, besides, `authorities` (REL-3.3).
    ///
    /// # Errors
    ///
    /// The [`ClientRefusal`] that says what no client can be built with.
    pub fn trusting(
        clock: Arc<dyn Clock>,
        authorities: &TrustedAuthorities,
    ) -> Result<HttpClient, ClientRefusal> {
        Ok(Self::of_settings(clock, tls_settings(authorities)?))
    }

    /// A client whose calls count their limits on `clock`, over the TLS of `settings`.
    pub(crate) fn of_settings(clock: Arc<dyn Clock>, settings: ClientConfig) -> HttpClient {
        let mut http_connector = HttpConnector::new();
        http_connector.enforce_http(false);
        http_connector.set_connect_timeout(Some(CONNECT_LIMIT));
        let connector = HttpsConnectorBuilder::new()
            .with_tls_config(settings)
            .https_or_http()
            .enable_all_versions()
            .wrap_connector(http_connector);
        let client = Client::builder(TokioExecutor::new()).build(connector);
        HttpClient { clock, client }
    }

    /// Sends `request` as `call` and reads its whole answer, within the limit of `call`.
    ///
    /// # Errors
    ///
    /// The [`OutboundFailure`] that ended the call without an answer.
    pub async fn send(
        &self,
        call: OutboundCall,
        request: OutboundRequest,
    ) -> Result<OutboundAnswer, OutboundFailure> {
        let maximum_answer_bytes = request.maximum_answer_bytes();
        let exchange = self.exchange(request.into_hyper(), maximum_answer_bytes);
        match within(&*self.clock, call.time_limit(), exchange).await {
            Ok(outcome) => outcome,
            Err(TimeLimitExpired) => Err(OutboundFailure::TimedOut),
        }
    }

    /// Sends `request` and reads its answer to the last byte.
    async fn exchange(
        &self,
        request: Request<RequestBody>,
        maximum_answer_bytes: u64,
    ) -> Result<OutboundAnswer, OutboundFailure> {
        let (status, headers, body) = self.head(request).await?;
        let body = read_body(body, maximum_answer_bytes).await?;
        Ok(OutboundAnswer::new(status, headers, body))
    }

    /// Sends `request` and reads the status and the headers of its answer.
    async fn head(
        &self,
        request: Request<RequestBody>,
    ) -> Result<(u16, Headers, Incoming), OutboundFailure> {
        let response = self.client.request(request).await.map_err(|error| {
            if error.is_connect() {
                OutboundFailure::Unreachable
            } else {
                OutboundFailure::Broken
            }
        })?;
        let status = response.status().as_u16();
        let headers = response
            .headers()
            .iter()
            .map(|(name, value)| (name.as_str().to_owned(), value.as_bytes().to_vec()))
            .collect();
        Ok((status, headers, response.into_body()))
    }

    /// Sends `request` as `call` and gives its answer as soon as its headers came: its body is read
    /// from [`OpenAnswer`], within what is left of the limit of `call`. Dropping the future, or the
    /// answer before its end, closes the call: its neighbor sees that nobody waits for it.
    ///
    /// # Errors
    ///
    /// The [`OutboundFailure`] that ended the call before the headers of its answer.
    pub async fn open(
        &self,
        call: OutboundCall,
        request: OutboundRequest,
    ) -> Result<OpenAnswer, OutboundFailure> {
        let maximum_answer_bytes = request.maximum_answer_bytes();
        let mut limit = self.clock.sleep(call.time_limit());
        let head = before(&mut limit, self.head(request.into_hyper())).await;
        let (status, headers, body) = head.unwrap_or(Err(OutboundFailure::TimedOut))?;
        let clock = Arc::clone(&self.clock);
        let reading = Reading::new(body, maximum_answer_bytes, clock, limit);
        Ok(OpenAnswer::new(status, headers, reading))
    }
}

/// Reads `body` frame by frame, data frames only, and stops as soon as it passes
/// `maximum_answer_bytes`.
async fn read_body(
    mut body: Incoming,
    maximum_answer_bytes: u64,
) -> Result<Vec<u8>, OutboundFailure> {
    let mut collected = Vec::new();
    while let Some(frame) = poll_fn(|context| Pin::new(&mut body).poll_frame(context)).await {
        let frame = frame.map_err(|_| OutboundFailure::Broken)?;
        if let Ok(data) = frame.into_data() {
            let total = collected.len().saturating_add(data.len());
            if u64::try_from(total).unwrap_or(u64::MAX) > maximum_answer_bytes {
                return Err(OutboundFailure::AnswerTooLarge);
            }
            collected.extend_from_slice(&data);
        }
    }
    Ok(collected)
}
