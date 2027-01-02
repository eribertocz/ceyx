//! The answers of the checks: a limit without body (CON-29.11) or an error with the body of
//! ERR-2.1 (CON-30.1), with the headers of CON-29.5, CON-29.7 and CON-29.4. The error of a
//! refused document carries its findings (CON-1.19, CON-13.9).

use ceyx_contracts::document::{
    AcceptedValue, Finding, Node, Rejection, SafeInteger, canonical_bytes,
};
use ceyx_contracts::error::{ErrorClass, Failure, RetryAfterSeconds};
use ceyx_contracts::generated::{ErrorDocument, write_error};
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
pub(crate) enum ErrorDetail<'a> {
    /// No such member.
    Nothing,
    /// `accepted`: the supported contract majors (CON-29.4).
    AcceptedMajors,
    /// `available_in`: the version that brings the route (CON-26.7).
    AvailableIn(ReleaseVersion),
    /// The findings of a refused document, whose first finding is the failure (CON-1.19).
    Findings(&'a Rejection),
    /// `accepted`: the values that would have been accepted (CON-13.9).
    Accepted(&'a [String]),
}

/// The answer `status` with no body (CON-29.11).
pub(crate) fn bare_answer(frame: AnswerFrame, status: u16) -> Answer {
    Answer {
        status,
        headers: headers(frame, false, None),
        body: Vec::new(),
        stream: None,
        work: None,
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
        work: None,
    }
}

/// The error answer that says `document`, of the class `class` (CON-30.1, CON-13.5).
pub(crate) fn document_answer(
    frame: AnswerFrame,
    document: &ErrorDocument,
    class: ErrorClass,
) -> Answer {
    let status = class.http_status();
    let mut body = write_error(document);
    if let Node::Object(members) = &mut body {
        members.extend(problem_members(&document.code, &document.message, status));
    }
    let wait = document.retry_after_seconds;
    let wait = wait.and_then(|seconds| u32::try_from(seconds.get()).ok());
    Answer {
        status,
        headers: headers(frame, true, wait),
        body: canonical_bytes(&body),
        stream: None,
        work: None,
    }
}

/// The members RFC 9457 adds to the error `code`, which says `message` with `status` (CON-30.1).
fn problem_members(code: &str, message: &str, status: u16) -> [(String, Node); 3] {
    let error_type = format!("{TYPE_PREFIX}{}", code.to_ascii_lowercase());
    let text = |name: &str, text: &str| (name.to_owned(), Node::Text(text.to_owned()));
    let status = Node::Integer(SafeInteger::from(u32::from(status)));
    [
        text("type", &error_type),
        text("title", message),
        ("status".to_owned(), status),
    ]
}

/// The members of the error body that `detail` adds (CON-13.9).
fn detail_members(request_id: Uuid, detail: ErrorDetail) -> Vec<(&'static str, Node)> {
    match detail {
        ErrorDetail::Nothing => Vec::new(),
        ErrorDetail::AcceptedMajors => {
            let majors = ContractMajor::SUPPORTED
                .iter()
                .filter_map(|major| SafeInteger::new(i64::from(major.number())))
                .map(Node::Integer)
                .collect();
            vec![("accepted", Node::List(majors))]
        }
        ErrorDetail::AvailableIn(version) => {
            vec![("available_in", Node::Text(version.to_string()))]
        }
        ErrorDetail::Findings(rejection) => findings_members(request_id, rejection),
        ErrorDetail::Accepted(values) => {
            let values = values
                .iter()
                .map(|value| Node::Text(value.clone()))
                .collect();
            vec![("accepted", Node::List(values))]
        }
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
    members.extend(detail_members(request_id, detail));
    let members = members
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value));
    let problem = problem_members(failure.code_text(), failure.message(), status);
    Node::Object(members.chain(problem).collect())
}

/// The members of the error body of `rejection` besides those of its code (CON-13.9): the
/// place, the accepted values and the limit of its first finding; `findings`, every finding kept
/// as a whole `ceyx.error` without `findings`, when there is more than one; and
/// `findings_omitted`, how many were left out, when some were (CON-1.19).
fn findings_members(request_id: Uuid, rejection: &Rejection) -> Vec<(&'static str, Node)> {
    let findings = rejection.findings();
    let kept = findings.as_slice();
    let mut members = kept.first().map(place_members).unwrap_or_default();
    if kept.len() > 1 {
        let items = kept
            .iter()
            .map(|finding| finding_document(request_id, finding))
            .collect();
        members.push(("findings", Node::List(items)));
    }
    let omitted = i64::try_from(findings.omitted()).ok();
    if let Some(omitted) = omitted
        .filter(|omitted| *omitted > 0)
        .and_then(SafeInteger::new)
    {
        members.push(("findings_omitted", Node::Integer(omitted)));
    }
    members
}

/// The `ceyx.error` document of `finding`, without `findings` and without the members HTTP
/// adds (CON-13.9).
fn finding_document(request_id: Uuid, finding: &Finding) -> Node {
    let failure = Failure::new(finding.code());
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
    members.extend(place_members(finding));
    Node::Object(
        members
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect(),
    )
}

/// The members of `finding` besides its code (CON-13.9): `location` with its pointer;
/// `accepted` when values are known, each integer that is a safe integer; `limit` with
/// `CYX_CON_LIMIT`.
fn place_members(finding: &Finding) -> Vec<(&'static str, Node)> {
    let pointer = Node::Text(finding.place().as_str().to_owned());
    let mut members = vec![(
        "location",
        Node::Object(vec![("pointer".to_owned(), pointer)]),
    )];
    let accepted: Vec<Node> = finding
        .accepted()
        .iter()
        .filter_map(|value| match value {
            AcceptedValue::Text(text) => Some(Node::Text(text.clone())),
            AcceptedValue::Integer(integer) => SafeInteger::new(*integer).map(Node::Integer),
            AcceptedValue::Boolean(boolean) => Some(Node::Boolean(*boolean)),
        })
        .collect();
    if !accepted.is_empty() {
        members.push(("accepted", Node::List(accepted)));
    }
    if let Some(limit) = finding.limit() {
        members.push(("limit", Node::Text(limit.name().as_str().to_owned())));
    }
    members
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
