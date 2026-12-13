//! The calls to the identity provider (SGN-2.2): at most the time of PRF-4 and 1 MiB each,
//! through the door HTTP client, which follows no redirect.

use std::fmt;
use std::future::Future;
use std::pin::Pin;

use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_http_client::{HttpClient, Method, OutboundCall, OutboundFailure, OutboundRequest};

/// The largest answer of the provider: 1 MiB (SGN-2.2).
pub const MOST_ANSWER_BYTES: u64 = 1_048_576;

/// The wait of `CYX_SIGN_PROVIDER_UNAVAILABLE`, in seconds.
const PROVIDER_WAIT_SECONDS: u32 = 30;

/// A request to the provider. Its `Debug` shows only its method and address: its headers and
/// body may hold a secret, a code or a verifier (SGN-1.3).
#[derive(Clone, PartialEq, Eq)]
pub struct ProviderRequest {
    /// The method: `GET` or `POST`.
    pub method: Method,
    /// The absolute `https` address.
    pub address: String,
    /// The headers, in their order.
    pub headers: Vec<(String, Vec<u8>)>,
    /// The body; empty for a `GET`.
    pub body: Vec<u8>,
}

impl fmt::Debug for ProviderRequest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ProviderRequest")
            .field("method", &self.method)
            .field("address", &self.address)
            .finish_non_exhaustive()
    }
}

/// The answer of the provider: its status and its whole body. Its `Debug` shows only the
/// status: the body may hold tokens (SGN-1.3).
#[derive(Clone, PartialEq, Eq)]
pub struct ProviderReply {
    /// The status code.
    pub status: u16,
    /// The whole body, at most 1 MiB.
    pub body: Vec<u8>,
}

impl fmt::Debug for ProviderReply {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ProviderReply")
            .field("status", &self.status)
            .finish_non_exhaustive()
    }
}

/// The future of a call to the provider: its answer, the way it ended without one, or a
/// failure of the caller.
pub type ProviderFuture<'a> = Pin<
    Box<dyn Future<Output = Result<Result<ProviderReply, OutboundFailure>, Failure>> + Send + 'a>,
>;

/// The calls to the identity provider. [`HttpClient`] makes them; a test makes them its own way.
pub trait ProviderCalls: Send + Sync {
    /// Sends `request` and reads its whole answer: at most 1 MiB, within the limit of
    /// [`OutboundCall::IdentityProvider`], following no redirect (SGN-2.2).
    fn call(&self, request: ProviderRequest) -> ProviderFuture<'_>;
}

impl ProviderCalls for HttpClient {
    fn call(&self, request: ProviderRequest) -> ProviderFuture<'_> {
        Box::pin(async move {
            let mut outbound =
                OutboundRequest::new(request.method, &request.address, MOST_ANSWER_BYTES)?;
            for (name, value) in &request.headers {
                outbound = outbound.with_header(name, value)?;
            }
            let outbound = outbound.with_body(request.body);
            Ok(self
                .send(OutboundCall::IdentityProvider, outbound)
                .await
                .map(|answer| ProviderReply {
                    status: answer.status(),
                    body: answer.into_body(),
                }))
        })
    }
}

/// `CYX_SIGN_PROVIDER_UNAVAILABLE`, with its wait.
pub(super) fn provider_unavailable() -> Failure {
    match RetryAfterSeconds::new(PROVIDER_WAIT_SECONDS) {
        Some(wait) => Failure::retry_after(RetryAfterErrorCode::SIGN_PROVIDER_UNAVAILABLE, wait),
        None => Failure::internal(),
    }
}

/// Whether `address` is an absolute `https` address with a host.
pub(super) fn is_https(address: &str) -> bool {
    address
        .strip_prefix("https://")
        .is_some_and(|rest| !rest.is_empty() && !rest.starts_with(['/', '?', '#']))
        && address.bytes().all(|byte| byte.is_ascii_graphic())
}
