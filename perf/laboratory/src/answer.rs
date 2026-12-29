//! An answer of the laboratory, with the headers of every answer of Accipiter.

use hyper::Response;
use hyper::body::Bytes;
use hyper::header::{HeaderName, HeaderValue};
use serde_json::{Map, Value};

use crate::body::AnswerBody;
use crate::problem::Problem;

/// The type of a document.
const JSON: &str = "application/json";

/// The type of an error (RFC 9457).
const PROBLEM: &str = "application/problem+json";

/// The type of a JWS.
const JOSE: &str = "application/jose";

/// The type of an Arrow stream.
const ARROW: &str = "application/vnd.apache.arrow.stream";

/// The body of an answer before it is sent.
pub(crate) enum Content {
    /// None.
    Nothing,
    /// A document, to which a case may add members.
    Document(Value),
    /// The document of an error.
    Problem(Value),
    /// A signed text.
    Signed(String),
    /// A result as JSON, in the parts it is made of.
    Result(Vec<Bytes>),
    /// A result as an Arrow stream.
    Stream(Bytes),
}

/// An answer.
pub(crate) struct Answer {
    /// The status.
    pub(crate) status: u16,
    /// Its own headers.
    pub(crate) headers: Vec<(&'static str, String)>,
    /// What it carries.
    pub(crate) content: Content,
}

impl Answer {
    /// The answer 200 with `document`.
    pub(crate) const fn document(document: Value) -> Self {
        Self::of(200, Content::Document(document))
    }

    /// The answer `status` with `content`.
    pub(crate) const fn of(status: u16, content: Content) -> Self {
        Self {
            status,
            headers: Vec::new(),
            content,
        }
    }

    /// The answer of `problem` to the request `request_id`.
    pub(crate) fn problem(problem: &Problem, request_id: &str) -> Self {
        let content = Content::Problem(problem.document(request_id));
        let mut answer = Self::of(problem.status, content);
        if problem.status == 401 {
            let challenge = "Bearer error=\"invalid_token\"".to_owned();
            answer.headers.push(("www-authenticate", challenge));
        }
        answer
    }

    /// Puts `members` in the document, in place of its own when it has them.
    pub(crate) fn put(&mut self, members: &Map<String, Value>) {
        if let Content::Document(Value::Object(document)) = &mut self.content {
            document.extend(members.clone());
        }
    }

    /// The answer as HTTP sends it, to the request `request_id`, whose body passes through
    /// `prepared`.
    pub(crate) fn response(
        self,
        request_id: &str,
        prepared: impl FnOnce(AnswerBody) -> AnswerBody,
    ) -> Response<AnswerBody> {
        let written = |document: Value| vec![Bytes::from(document.to_string())];
        let (media_type, parts, is_whole) = match self.content {
            Content::Nothing => (None, Vec::new(), true),
            Content::Document(document) => (Some(JSON), written(document), true),
            Content::Problem(document) => (Some(PROBLEM), written(document), true),
            Content::Signed(text) => (Some(JOSE), vec![Bytes::from(text)], true),
            Content::Result(parts) => (Some(JSON), parts, true),
            Content::Stream(bytes) => (Some(ARROW), vec![bytes], false),
        };
        let mut response = Response::new(prepared(AnswerBody::new(parts, is_whole)));
        *response.status_mut() = self.status.try_into().unwrap_or_default();
        let headers = response.headers_mut();
        for (name, value) in [
            ("accipiter-request-id", request_id),
            ("cache-control", "no-store"),
            ("x-content-type-options", "nosniff"),
        ]
        .into_iter()
        .chain(media_type.map(|media_type| ("content-type", media_type)))
        .chain(
            self.headers
                .iter()
                .map(|(name, value)| (*name, value.as_str())),
        ) {
            if let Ok(value) = HeaderValue::from_str(value) {
                headers.insert(HeaderName::from_static(name), value);
            }
        }
        response
    }
}
