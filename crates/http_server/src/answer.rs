//! The answers of the checks: a limit without body (CON-29.11) or an error with the body of
//! ERR-2.1 (CON-30.1), with the headers of CON-29.5, CON-29.7 and CON-29.4.

use ceyx_contracts::document::{Node, SafeInteger, canonical_bytes};
use ceyx_contracts::error::{Failure, RetryAfterSeconds};
use uuid::Uuid;

use crate::request::{Answer, ContractMajor};
use crate::version::ReleaseVersion;

/// The source of every error these checks give (CON-13.9).
const SOURCE: &str = "ceyx";

/// The contract of the error body and its version (CON-13.9).
const ERROR_CONTRACT: &str = "ceyx.error";

/// The version of the contract `ceyx.error`.
const ERROR_CONTRACT_VERSION: &str = "1.0.0";

/// The prefix of the `type` of an error (CON-30.1).
const TYPE_PREFIX: &str = "urn:ceyx:error:";

/// The media type of an error body (ERR-2.1).
const PROBLEM_MEDIA_TYPE: &str = "application/problem+json";

/// The cache directive of every answer of the checks: each is an error (CON-29.7).
const NO_STORE: &str = "no-store";

/// The header of the request identifier (CON-29.5).
pub(crate) const REQUEST_ID_HEADER: &str = "Ceyx-Request-Id";

/// The header of the cache directive (CON-29.7).
pub(crate) const CACHE_CONTROL_HEADER: &str = "Cache-Control";

/// The header of the contract major version (CON-29.4).
pub(crate) const CONTRACT_VERSION_HEADER: &str = "Ceyx-Contract-Version";

/// The header of the media type of the body.
pub(crate) const CONTENT_TYPE_HEADER: &str = "Content-Type";

/// The header of the wait before trying again (CON-30.1).
const RETRY_AFTER_HEADER: &str = "Retry-After";

/// What an answer of the checks holds besides its status and body.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AnswerFrame {
    /// The identifier of the request (ERR-6.1).
    pub(crate) request_id: Uuid,
    /// Whether the path is under `/api` or `/program`: the answer then carries the newest
    /// contract major (CON-29.4).
    pub(crate) under_contract: bool,
}

/// The member of an error body that only some codes carry (CON-13.9).
#[derive(Clone, Copy, Debug)]
pub(crate) enum ErrorDetail {
    /// No such member.
    Nothing,
    /// `accepted`: the supported contract majors (CON-29.4).
    AcceptedMajors,
    /// `available_in`: the version that brings the route (CON-26.7).
    AvailableIn(ReleaseVersion),
}

/// The answer `status` with no body (CON-29.11).
pub(crate) fn bare_answer(frame: AnswerFrame, status: u16) -> Answer {
    Answer {
        status,
        headers: headers(frame, false, None),
        body: Vec::new(),
        stream: None,
    }
}

/// The error answer of `failure` with `detail` (CON-30.1, ERR-2.1, CON-13.10).
pub(crate) fn error_answer(frame: AnswerFrame, failure: Failure, detail: ErrorDetail) -> Answer {
    let status = failure.class().http_status();
    error_answer_with_status(frame, failure, detail, status)
}

/// The error answer of `failure` with `detail`, answered with `status`, which its body states
/// (CON-30.1, CON-45.7).
pub(crate) fn error_answer_with_status(
    frame: AnswerFrame,
    failure: Failure,
    detail: ErrorDetail,
    status: u16,
) -> Answer {
    let wait = failure.retry_after_seconds().map(RetryAfterSeconds::get);
    Answer {
        status,
        headers: headers(frame, true, wait),
        body: canonical_bytes(&error_body(frame.request_id, failure, detail, status)),
        stream: None,
    }
}

/// The body of the error of `failure`: the members of `ceyx.error` and those of RFC 9457.
fn error_body(request_id: Uuid, failure: Failure, detail: ErrorDetail, status: u16) -> Node {
    let text = |value: &str| Node::Text(value.to_owned());
    let mut members = vec![
        ("contract", text(ERROR_CONTRACT)),
        ("contract_version", text(ERROR_CONTRACT_VERSION)),
        ("code", text(failure.code_text())),
        ("class", text(failure.class().name())),
        ("source", text(SOURCE)),
        ("message", text(failure.message())),
        (
            "request_id",
            Node::Text(request_id.hyphenated().to_string()),
        ),
    ];
    if let Some(wait) = failure
        .retry_after_seconds()
        .and_then(|wait| SafeInteger::new(i64::from(wait.get())))
    {
        members.push(("retry_after_seconds", Node::Integer(wait)));
    }
    match detail {
        ErrorDetail::Nothing => {}
        ErrorDetail::AcceptedMajors => {
            let majors = ContractMajor::SUPPORTED
                .iter()
                .filter_map(|major| SafeInteger::new(i64::from(major.number())))
                .map(Node::Integer)
                .collect();
            members.push(("accepted", Node::List(majors)));
        }
        ErrorDetail::AvailableIn(version) => {
            members.push(("available_in", Node::Text(version.to_string())));
        }
    }
    let error_type = format!("{TYPE_PREFIX}{}", failure.code_text().to_ascii_lowercase());
    members.push(("type", Node::Text(error_type)));
    members.push(("title", text(failure.message())));
    if let Some(status) = SafeInteger::new(i64::from(status)) {
        members.push(("status", Node::Integer(status)));
    }
    Node::Object(
        members
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect(),
    )
}

/// The header lines of an error answer, in the order of CON-29.5, CON-29.7, CON-29.4, the
/// media type of the body and the wait of CON-30.1.
fn headers(frame: AnswerFrame, has_body: bool, wait: Option<u32>) -> Vec<(String, String)> {
    let mut lines = vec![
        (REQUEST_ID_HEADER, frame.request_id.hyphenated().to_string()),
        (CACHE_CONTROL_HEADER, NO_STORE.to_owned()),
    ];
    if frame.under_contract {
        let newest = ContractMajor::NEWEST.number().to_string();
        lines.push((CONTRACT_VERSION_HEADER, newest));
    }
    if has_body {
        lines.push((CONTENT_TYPE_HEADER, PROBLEM_MEDIA_TYPE.to_owned()));
    }
    if let Some(wait) = wait {
        lines.push((RETRY_AFTER_HEADER, wait.to_string()));
    }
    lines
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}
