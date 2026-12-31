//! One request to Accipiter, which can be sent more than once.

use ceyx_contracts::error::Failure;
use ceyx_http_client::{Method, OutboundCall, OutboundRequest};
use ceyx_text::collation::InterfaceLanguage;

use crate::caller::{Caller, SessionTicket};
use crate::document::MOST_BYTES;
use crate::query::RequestIdentifier;

/// The most characters of an identifier in a path.
const LONGEST_IDENTIFIER: usize = 200;

/// A request to Accipiter.
pub(crate) struct Ask<'a> {
    /// Its row of PRF-4.
    pub(crate) call: OutboundCall,
    /// Its method.
    method: Method,
    /// Its path and its parameters.
    path: String,
    /// For whom; `None` for a function that needs no token.
    pub(crate) caller: Option<&'a Caller>,
    /// The ticket of its session.
    ticket: Option<&'a SessionTicket>,
    /// The language of its texts.
    language: Option<InterfaceLanguage>,
    /// Its body, a JSON document.
    body: Option<Vec<u8>>,
    /// The largest answer read, in bytes.
    most_bytes: u64,
}

impl<'a> Ask<'a> {
    /// The request `method` of `path` as `call`, for `caller`, whose answer is a small document.
    pub(crate) const fn new(
        call: OutboundCall,
        method: Method,
        path: String,
        caller: Option<&'a Caller>,
    ) -> Self {
        Self {
            call,
            method,
            path,
            caller,
            ticket: None,
            language: None,
            body: None,
            most_bytes: MOST_BYTES,
        }
    }

    /// The request in the session of `ticket`.
    pub(crate) const fn in_session(mut self, ticket: &'a SessionTicket) -> Self {
        self.ticket = Some(ticket);
        self
    }

    /// The request whose texts are asked in `language` (DSG-9.4).
    pub(crate) const fn in_language(mut self, language: InterfaceLanguage) -> Self {
        self.language = Some(language);
        self
    }

    /// The request with the JSON document `body`.
    pub(crate) fn with_body(mut self, body: Vec<u8>) -> Self {
        self.body = Some(body);
        self
    }

    /// The request whose answer has at most `most_bytes` bytes.
    pub(crate) const fn at_most(mut self, most_bytes: u64) -> Self {
        self.most_bytes = most_bytes;
        self
    }

    /// Whether an answer of the status `status` has what was asked: 202 is only that of a cancellation
    /// that is on its way (Accipiter API-6.2).
    pub(crate) fn is_answered_by(&self, status: u16) -> bool {
        status == 200 || (status == 202 && self.method == Method::Delete)
    }

    /// The request as it leaves for the Accipiter at `address`. The token and the ticket go only in
    /// headers (Accipiter API-2.3).
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when a part of it cannot be written in HTTP.
    pub(crate) fn request(&self, address: &str) -> Result<OutboundRequest, Failure> {
        let address = format!("{address}{}", self.path);
        let mut request = OutboundRequest::new(self.method, &address, self.most_bytes)?;
        if let Some(caller) = self.caller {
            let value = format!("Bearer {}", caller.token.expose());
            request = request.with_header("authorization", value.as_bytes())?;
        }
        if let Some(ticket) = self.ticket {
            request = request.with_header("accipiter-session", ticket.expose().as_bytes())?;
        }
        if let Some(language) = self.language {
            let tag: &[u8] = match language {
                InterfaceLanguage::English => b"en",
                InterfaceLanguage::Spanish => b"es",
            };
            request = request.with_header("accept-language", tag)?;
        }
        match &self.body {
            None => Ok(request),
            Some(body) => Ok(request
                .with_header("content-type", b"application/json")?
                .with_body(body.clone())),
        }
    }
}

/// The path `folder` followed by the identifier `request`.
///
/// # Errors
///
/// `CYX_INTERNAL` when it is not an identifier Accipiter gives: nothing else enters an address.
pub(crate) fn path_of(folder: &str, request: &RequestIdentifier) -> Result<String, Failure> {
    let identifier = &request.0;
    let is_one = (1..=LONGEST_IDENTIFIER).contains(&identifier.len())
        && identifier
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
    is_one
        .then(|| format!("{folder}/{identifier}"))
        .ok_or_else(Failure::internal)
}
