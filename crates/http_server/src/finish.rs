//! The answer the server writes for a reply: its status, every header line, and its body in
//! the coding the caller accepts (CON-29.8), the identity of its document (CON-29.6), with the
//! headers of ADM-8.4 on every answer.

use ceyx_contracts::error::Failure;
use ceyx_telemetry::Outcome;

use crate::answer::{
    AnswerFrame, CACHE_CONTROL_HEADER, CONTENT_TYPE_HEADER, CONTRACT_VERSION_HEADER, ErrorDetail,
    REQUEST_ID_HEADER, error_answer, error_answer_with_status,
};
use crate::encoding::{AcceptedCodings, ContentCoding, json_body};
use crate::reply::{EntityTag, Reply, ReplyBody, Status};
use crate::request::{Answer, ContractMajor};
use crate::security::{ContentPolicy, security_headers};

/// The header of the coding of the body.
const CONTENT_ENCODING_HEADER: &str = "Content-Encoding";

/// The header of the identity of the document of an answer (CON-29.6).
const ENTITY_TAG_HEADER: &str = "ETag";

/// The header of the address of a redirect.
const LOCATION_HEADER: &str = "Location";

/// The header that sets a cookie.
const SET_COOKIE_HEADER: &str = "Set-Cookie";

/// The media type of a JSON answer (CON-26.3).
const JSON_MEDIA_TYPE: &str = "application/json";

/// The answer to `reply`, for a request whose frame is `frame` and which accepts `accepted`,
/// and its outcome (ADM-6.11).
pub(crate) fn finish(
    reply: Reply,
    frame: AnswerFrame,
    accepted: AcceptedCodings,
) -> (Answer, Outcome) {
    let status = match &reply.outcome {
        Ok(status) => status.clone(),
        Err(failure) => return failed(&reply, *failure, frame),
    };
    let cookie_lines = reply
        .cookies
        .iter()
        .map(|cookie| (SET_COOKIE_HEADER.to_owned(), cookie.header_value()));
    let (body, media_type, coding, policy) = match encoded(reply.body, accepted) {
        Ok(encoded) => encoded,
        Err(failure) => {
            let answer = error_answer(frame, failure, ErrorDetail::Nothing);
            let outcome = Outcome::Error(failure.class());
            return (secured(answer, ContentPolicy::Application), outcome);
        }
    };
    let mut headers = vec![
        (REQUEST_ID_HEADER, frame.request_id.hyphenated().to_string()),
        (
            CACHE_CONTROL_HEADER,
            reply.caching.header_value().to_owned(),
        ),
    ];
    if frame.under_contract {
        let major = ContractMajor::NEWEST.number().to_string();
        headers.push((CONTRACT_VERSION_HEADER, major));
    }
    headers.extend(media_type.map(|media_type| (CONTENT_TYPE_HEADER, media_type)));
    headers.extend(coding.map(|coding| (CONTENT_ENCODING_HEADER, coding.as_str().to_owned())));
    headers.extend(status_lines(&status, reply.entity_tag));
    let mut headers: Vec<(String, String)> = headers
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect();
    headers.extend(cookie_lines);
    let answer = Answer {
        status: status.code(),
        headers,
        body,
    };
    (secured(answer, policy), Outcome::Ok)
}

/// The error answer of `reply`, whose failure is `failure`, with its cookies, and its outcome:
/// the findings of a refused document (CON-1.19), with the status of its failure (CON-30.1).
fn failed(reply: &Reply, failure: Failure, frame: AnswerFrame) -> (Answer, Outcome) {
    let status = reply.failure_status.code(failure);
    let detail = reply
        .rejection
        .as_ref()
        .map_or(ErrorDetail::Nothing, ErrorDetail::Findings);
    let mut answer = error_answer_with_status(frame, failure, detail, status);
    answer.headers.extend(
        reply
            .cookies
            .iter()
            .map(|cookie| (SET_COOKIE_HEADER.to_owned(), cookie.header_value())),
    );
    let outcome = Outcome::Error(failure.class());
    (secured(answer, ContentPolicy::Application), outcome)
}

/// The lines that follow from `status` for a document with `entity_tag`: the `Location` of a
/// redirect (CON-30.3), and the strong `ETag` on a 200 and a 304 only (CON-29.6).
fn status_lines(
    status: &Status,
    entity_tag: Option<EntityTag>,
) -> impl Iterator<Item = (&'static str, String)> {
    let location = status
        .location()
        .map(|address| (LOCATION_HEADER, address.as_str().to_owned()));
    let tagged = matches!(status, Status::Ok | Status::NotModified);
    let entity_tag = entity_tag
        .filter(|_| tagged)
        .map(|entity_tag| (ENTITY_TAG_HEADER, entity_tag.header_value()));
    location.into_iter().chain(entity_tag)
}

/// The body to send, its media type, its coding and its policy.
type Encoded = (
    Vec<u8>,
    Option<String>,
    Option<ContentCoding>,
    ContentPolicy,
);

/// The body `body` as it is sent to a caller that accepts `accepted`.
///
/// # Errors
///
/// `CYX_INTERNAL` when the compression of a JSON body fails.
fn encoded(body: ReplyBody, accepted: AcceptedCodings) -> Result<Encoded, Failure> {
    match body {
        ReplyBody::Empty => Ok((Vec::new(), None, None, ContentPolicy::Application)),
        ReplyBody::Json(bytes) => {
            let (bytes, coding) = json_body(bytes, accepted)?;
            let media_type = Some(JSON_MEDIA_TYPE.to_owned());
            Ok((bytes, media_type, coding, ContentPolicy::Application))
        }
        ReplyBody::File(file) => {
            let available: Vec<ContentCoding> =
                file.compressed.iter().map(|(coding, _)| *coding).collect();
            let chosen = accepted.choose(&available);
            let bytes = chosen
                .and_then(|chosen| {
                    file.compressed
                        .into_iter()
                        .find(|(coding, _)| *coding == chosen)
                        .map(|(_, bytes)| bytes)
                })
                .unwrap_or(file.bytes);
            Ok((bytes, Some(file.media_type), chosen, file.policy))
        }
    }
}

/// `answer` with the seven headers of ADM-8.4 after its own, its policy that of `policy`.
pub(crate) fn secured(mut answer: Answer, policy: ContentPolicy) -> Answer {
    answer.headers.extend(security_headers(policy));
    answer
}
