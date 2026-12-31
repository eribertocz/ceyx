//! The answer the server writes for a reply: its status, every header line, and its body in
//! the coding the caller accepts (CON-29.8), the identity of its document (CON-29.6), with the
//! headers of ADM-8.4 on every answer. An event stream is never compressed nor stored
//! (CON-33.6).

use ceyx_contracts::error::Failure;
use ceyx_telemetry::Outcome;

use crate::answer::{
    AnswerFrame, CACHE_CONTROL_HEADER, CONTENT_TYPE_HEADER, CONTRACT_VERSION_HEADER, ErrorDetail,
    REQUEST_ID_HEADER, document_answer, error_answer, error_answer_with_status,
};
use crate::download::{Download, DownloadWork};
use crate::encoding::{AcceptedCodings, ContentCoding, json_body};
use crate::event_stream::EventStream;
use crate::frames::{FRAMES_MEDIA_TYPE, Frames};
use crate::reply::{Caching, EntityTag, FailureDetail, Reply, ReplyBody, Status};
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

/// The header that names the file a download is saved as (CON-67.7).
const CONTENT_DISPOSITION_HEADER: &str = "Content-Disposition";

/// The media type of an event stream (CON-33.6).
const EVENT_STREAM_MEDIA_TYPE: &str = "text/event-stream";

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
    let encoded = match encoded(reply.body, accepted) {
        Ok(encoded) => encoded,
        Err(failure) => {
            let answer = error_answer(frame, failure, ErrorDetail::Nothing);
            let outcome = Outcome::Error(failure.class());
            return (secured(answer, ContentPolicy::Application), outcome);
        }
    };
    let mut headers = leading_lines(frame, encoded.caching.unwrap_or(reply.caching));
    let Encoded {
        bytes,
        media_type,
        coding,
        policy,
        stream,
        work,
        attachment,
        ..
    } = encoded;
    headers.extend(media_type.map(|media_type| (CONTENT_TYPE_HEADER, media_type)));
    headers.extend(attachment.map(|value| (CONTENT_DISPOSITION_HEADER, value)));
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
        body: bytes,
        stream,
        work,
    };
    (secured(answer, policy), Outcome::Ok)
}

/// The first lines of an answer that succeeded: the request identifier (CON-29.5), the cache
/// directive `caching` (CON-29.7) and, under a contract, its version (CON-29.4).
fn leading_lines(frame: AnswerFrame, caching: Caching) -> Vec<(&'static str, String)> {
    let mut lines = vec![
        (REQUEST_ID_HEADER, frame.request_id.hyphenated().to_string()),
        (CACHE_CONTROL_HEADER, caching.header_value().to_owned()),
    ];
    if frame.under_contract {
        let major = ContractMajor::NEWEST.number().to_string();
        lines.push((CONTRACT_VERSION_HEADER, major));
    }
    lines
}

/// The error answer of `reply`, whose failure is `failure`, with its cookies, and its outcome:
/// the findings of a refused document (CON-1.19), with the status of its failure (CON-30.1).
fn failed(reply: &Reply, failure: Failure, frame: AnswerFrame) -> (Answer, Outcome) {
    let status = reply.failure_status.code(failure);
    let class = reply.detail.class(failure);
    let detail = match (&reply.rejection, &reply.detail) {
        (Some(rejection), _) => ErrorDetail::Findings(rejection),
        (None, FailureDetail::AvailableIn(version)) => ErrorDetail::AvailableIn(*version),
        (None, FailureDetail::Accepted(values)) => ErrorDetail::Accepted(values),
        (None, FailureDetail::Nothing | FailureDetail::Document(_)) => ErrorDetail::Nothing,
    };
    let mut answer = match &reply.detail {
        FailureDetail::Document(document) => document_answer(frame, document, class),
        _ => error_answer_with_status(frame, failure, detail, status),
    };
    answer.headers.extend(
        reply
            .cookies
            .iter()
            .map(|cookie| (SET_COOKIE_HEADER.to_owned(), cookie.header_value())),
    );
    (
        secured(answer, ContentPolicy::Application),
        Outcome::Error(class),
    )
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

/// A body as it is sent.
struct Encoded {
    /// The bytes to send.
    bytes: Vec<u8>,
    /// Its media type.
    media_type: Option<String>,
    /// Its coding.
    coding: Option<ContentCoding>,
    /// Its policy (ADM-8.9).
    policy: ContentPolicy,
    /// The cache directive the kind of body requires, in place of the reply's.
    caching: Option<Caching>,
    /// The event stream whose messages follow the bytes.
    stream: Option<EventStream>,
    /// What writes the stream of a download or of a panel call.
    work: Option<DownloadWork>,
    /// The name a download is saved as.
    attachment: Option<String>,
}

impl Encoded {
    /// `bytes` of `media_type` in `coding`, with `policy`: no stream, the reply's cache
    /// directive.
    const fn whole(
        bytes: Vec<u8>,
        media_type: Option<String>,
        coding: Option<ContentCoding>,
        policy: ContentPolicy,
    ) -> Self {
        Self {
            bytes,
            media_type,
            coding,
            policy,
            caching: None,
            stream: None,
            work: None,
            attachment: None,
        }
    }
}

/// The body `body` as it is sent to a caller that accepts `accepted`. An event stream is
/// `text/event-stream`, `no-store`, never compressed, with the policy of the application
/// (CON-33.6, ADM-8.9); so is a download, of its own media type, with the name it is saved as
/// (CON-67.7), and so are the frames of a panel call (CON-32.1).
///
/// # Errors
///
/// `CYX_INTERNAL` when the compression of a JSON body fails.
fn encoded(body: ReplyBody, accepted: AcceptedCodings) -> Result<Encoded, Failure> {
    match body {
        ReplyBody::Empty => Ok(Encoded::whole(
            Vec::new(),
            None,
            None,
            ContentPolicy::Application,
        )),
        ReplyBody::Json(bytes) => {
            let (bytes, coding) = json_body(bytes, accepted)?;
            let media_type = Some(JSON_MEDIA_TYPE.to_owned());
            Ok(Encoded::whole(
                bytes,
                media_type,
                coding,
                ContentPolicy::Application,
            ))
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
            Ok(Encoded::whole(
                bytes,
                Some(file.media_type),
                chosen,
                file.policy,
            ))
        }
        ReplyBody::EventStream(stream) => Ok(streamed(EVENT_STREAM_MEDIA_TYPE.to_owned(), stream)),
        ReplyBody::Download(download) => Ok(downloaded(download)),
        ReplyBody::Frames(frames) => Ok(framed(frames)),
    }
}

/// The file `download` as it is sent, with the name it is saved as.
fn downloaded(download: Download) -> Encoded {
    let name = format!("attachment; filename=\"{}\"", download.file_name);
    let media_type = download.media_type.clone();
    let (stream, work) = download.into_course();
    Encoded {
        work: Some(work),
        attachment: Some(name),
        ..streamed(media_type, stream)
    }
}

/// The frames `frames` of a panel call as they are sent.
fn framed(frames: Frames) -> Encoded {
    let (stream, work) = frames.into_course();
    Encoded {
        work: Some(work),
        ..streamed(FRAMES_MEDIA_TYPE.to_owned(), stream)
    }
}

/// A body streamed as it comes, of `media_type`, never compressed nor stored, with the policy
/// of the application (CON-33.6, CON-67.7).
fn streamed(media_type: String, stream: EventStream) -> Encoded {
    Encoded {
        bytes: Vec::new(),
        media_type: Some(media_type),
        coding: None,
        policy: ContentPolicy::Application,
        caching: Some(Caching::NoStore),
        stream: Some(stream),
        work: None,
        attachment: None,
    }
}

/// `answer` with the seven headers of ADM-8.4 after its own, its policy that of `policy`.
pub(crate) fn secured(mut answer: Answer, policy: ContentPolicy) -> Answer {
    answer.headers.extend(security_headers(policy));
    answer
}
