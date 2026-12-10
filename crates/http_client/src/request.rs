//! An outbound request: its method, address, headers, body and the largest answer it accepts.

use std::fmt;

use ceyx_contracts::error::Failure;
use hyper::header::{HeaderName, HeaderValue};
use hyper::{Request, Uri};

use crate::body::RequestBody;

/// The method of a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// `GET`.
    Get,
    /// `HEAD`.
    Head,
    /// `PUT`.
    Put,
    /// `POST`.
    Post,
    /// `DELETE`.
    Delete,
}

impl Method {
    /// The method of `hyper`.
    fn to_hyper(self) -> hyper::Method {
        match self {
            Method::Get => hyper::Method::GET,
            Method::Head => hyper::Method::HEAD,
            Method::Put => hyper::Method::PUT,
            Method::Post => hyper::Method::POST,
            Method::Delete => hyper::Method::DELETE,
        }
    }
}

/// A request to a neighbor.
pub struct OutboundRequest {
    /// The method.
    method: Method,
    /// The absolute address, `http` or `https`, with a host.
    address: Uri,
    /// The headers, in the order they were added.
    headers: Vec<(HeaderName, HeaderValue)>,
    /// The body; empty when none was given.
    body: Vec<u8>,
    /// The largest answer body accepted, in bytes.
    maximum_answer_bytes: u64,
}

impl OutboundRequest {
    /// A request of `method` to `address`, whose answer body may hold up to
    /// `maximum_answer_bytes` bytes.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when `address` is not absolute, its scheme not `http` or `https`, or it
    /// has no host: a wrong address is a defect of the caller.
    pub fn new(
        method: Method,
        address: &str,
        maximum_answer_bytes: u64,
    ) -> Result<OutboundRequest, Failure> {
        let address: Uri = address.parse().map_err(|_| Failure::internal())?;
        let scheme_allowed = matches!(address.scheme_str(), Some("http" | "https"));
        let has_host = address.host().is_some_and(|host| !host.is_empty());
        if !scheme_allowed || !has_host {
            return Err(Failure::internal());
        }
        Ok(OutboundRequest {
            method,
            address,
            headers: Vec::new(),
            body: Vec::new(),
            maximum_answer_bytes,
        })
    }

    /// The request with the header `name: value` added after the others; a name added twice is
    /// sent twice.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when the name or the value is not a valid header name or value.
    pub fn with_header(mut self, name: &str, value: &[u8]) -> Result<OutboundRequest, Failure> {
        let name = HeaderName::from_bytes(name.as_bytes()).map_err(|_| Failure::internal())?;
        let value = HeaderValue::from_bytes(value).map_err(|_| Failure::internal())?;
        self.headers.push((name, value));
        Ok(self)
    }

    /// The request with `body` as its body.
    #[must_use]
    pub fn with_body(mut self, body: Vec<u8>) -> OutboundRequest {
        self.body = body;
        self
    }

    /// The largest answer body accepted, in bytes.
    pub(crate) fn maximum_answer_bytes(&self) -> u64 {
        self.maximum_answer_bytes
    }

    /// The request of `hyper`.
    pub(crate) fn into_hyper(self) -> Request<RequestBody> {
        let mut request = Request::new(RequestBody::new(self.body));
        *request.method_mut() = self.method.to_hyper();
        *request.uri_mut() = self.address;
        let headers = request.headers_mut();
        for (name, value) in self.headers {
            headers.append(name, value);
        }
        request
    }
}

impl fmt::Debug for OutboundRequest {
    /// Only the method and the host: never the path, the query, a header or the body, which can
    /// hold a credential (ENG-3.10).
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OutboundRequest")
            .field("method", &self.method)
            .field("host", &self.address.host().unwrap_or_default())
            .finish_non_exhaustive()
    }
}
