//! A request of the S3 store before it is signed, and its signing (STO-4.12, STO-4.13).

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::error::Failure;
use ceyx_crypto::sha256;
use ceyx_http_client::{Method, OutboundRequest};

use super::s3_location::{S3Location, Target};
use super::s3_time::amz_date;
use super::signature::{SignedParts, authorization, canonical_query, hex};
use super::signing_keys::SigningKeys;

/// A request before it is signed; it is signed again for each retry.
pub(super) struct UnsignedRequest {
    /// The method.
    pub(super) method: Method,
    /// Where it goes.
    pub(super) target: Target,
    /// The query parameters, not encoded.
    pub(super) query: Vec<(String, String)>,
    /// The headers it signs beside those of every request: `if-none-match`, `range`.
    pub(super) signed_headers: Vec<(String, String)>,
    /// The headers it sends unsigned: `content-type`.
    pub(super) unsigned_headers: Vec<(String, String)>,
    /// The body.
    pub(super) body: Vec<u8>,
    /// The largest answer body accepted.
    pub(super) maximum_answer_bytes: u64,
}

impl UnsignedRequest {
    /// A request of `method` to `target`, with no query, no header of its own and no body.
    pub(super) fn new(method: Method, target: Target, maximum_answer_bytes: u64) -> Self {
        Self {
            method,
            target,
            query: Vec::new(),
            signed_headers: Vec::new(),
            unsigned_headers: Vec::new(),
            body: Vec::new(),
            maximum_answer_bytes,
        }
    }

    /// This request signed at `time` with `keys` for the region of `location`: the headers
    /// `host`, `x-amz-content-sha256`, `x-amz-date`, its own, `x-amz-security-token` with a
    /// session token, and then `authorization`.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when `time` cannot be written or a header is not valid: a defect.
    pub(super) fn signed(
        &self,
        time: WallTime,
        location: &S3Location,
        keys: &dyn SigningKeys,
    ) -> Result<OutboundRequest, Failure> {
        let body_hash = hex(&sha256(&self.body));
        let mut headers = vec![
            ("host".to_owned(), self.target.authority.clone()),
            ("x-amz-content-sha256".to_owned(), body_hash.clone()),
            (
                "x-amz-date".to_owned(),
                amz_date(time).ok_or_else(Failure::internal)?,
            ),
        ];
        headers.extend(self.signed_headers.iter().cloned());
        if let Some(token) = keys.session_token() {
            headers.push(("x-amz-security-token".to_owned(), token.to_owned()));
        }
        let parts = SignedParts {
            method: method_text(self.method),
            path: &self.target.path,
            query: &self.query,
            headers: &headers,
            body_hash: &body_hash,
        };
        let authorization = authorization(&parts, time, location.region(), keys)?;
        let address = self.target.address(&canonical_query(&self.query));
        let mut request = OutboundRequest::new(self.method, &address, self.maximum_answer_bytes)?;
        for (name, value) in headers.iter().chain(&self.unsigned_headers) {
            request = request.with_header(name, value.as_bytes())?;
        }
        request = request.with_header("authorization", authorization.as_bytes())?;
        Ok(request.with_body(self.body.clone()))
    }
}

/// The text of `method`.
fn method_text(method: Method) -> &'static str {
    match method {
        Method::Get => "GET",
        Method::Head => "HEAD",
        Method::Put => "PUT",
        Method::Post => "POST",
        Method::Delete => "DELETE",
    }
}
