//! The answer of an outbound call.

use std::fmt;

/// The headers of an answer: each name in lowercase, with its value bytes.
pub(crate) type Headers = Vec<(String, Vec<u8>)>;

/// The answer of a neighbor: its status, its headers and its whole body.
pub struct OutboundAnswer {
    /// The status code.
    status: u16,
    /// Each header name in lowercase, with its value bytes.
    headers: Headers,
    /// The body, read to its end.
    body: Vec<u8>,
}

impl OutboundAnswer {
    /// The answer of these parts.
    pub(crate) fn new(status: u16, headers: Headers, body: Vec<u8>) -> Self {
        Self {
            status,
            headers,
            body,
        }
    }

    /// The status code.
    #[must_use]
    pub fn status(&self) -> u16 {
        self.status
    }

    /// Each header name in lowercase with its value bytes, in the order the answer's header map
    /// gives them.
    #[must_use]
    pub fn headers(&self) -> &[(String, Vec<u8>)] {
        &self.headers
    }

    /// The whole body.
    #[must_use]
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// The whole body, taken.
    #[must_use]
    pub fn into_body(self) -> Vec<u8> {
        self.body
    }
}

impl fmt::Debug for OutboundAnswer {
    /// Only the status and the length of the body: never a header or the body (ENG-3.10).
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OutboundAnswer")
            .field("status", &self.status)
            .field("body_length", &self.body.len())
            .finish_non_exhaustive()
    }
}
