//! What a handler answers (the handler interface): a status of CON-30.2 or one of the two
//! redirects of CON-30.3, or a failure (CON-30.1); a body; the cache directive (CON-29.7); and
//! the cookies of ADM-8.5; the strong entity tag of the document it answers (CON-29.6); and,
//! for a refused document, its findings (CON-1.19). The server writes every header from these,
//! and nothing else. A body may be an event stream, whose bytes the handler sends as they come
//! (CON-33.6).

use std::task::{Context, Poll};

use ceyx_contracts::document::{DocumentIdentity, Finding, Rejection};
use ceyx_contracts::error::{ErrorCode, Failure};

use tokio::sync::mpsc;

use crate::cookie::SetCookie;
use crate::encoding::ContentCoding;
use crate::security::ContentPolicy;
use crate::version::ReleaseVersion;

/// An address an answer redirects to: no control character, no space.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RedirectAddress(String);

impl RedirectAddress {
    /// The address `text`, or `None` when it is empty or holds a control character, a space
    /// or a character outside ASCII.
    #[must_use]
    pub fn new(text: String) -> Option<Self> {
        let is_address = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_graphic());
        is_address.then_some(Self(text))
    }

    /// The address.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The strong entity tag of the document of an answer (CON-29.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EntityTag {
    /// The identity of the document (CON-1.5).
    Identity(DocumentIdentity),
    /// A number that names the state of the document, such as the step of its sequence
    /// (CON-46.1).
    Number(u64),
}

impl EntityTag {
    /// The value of the `ETag` header: the tag between quotes.
    pub(crate) fn header_value(&self) -> String {
        match self {
            Self::Identity(identity) => format!("\"{}\"", identity.as_str()),
            Self::Number(number) => format!("\"{number}\""),
        }
    }
}

/// The status of an answer that succeeded. No other redirect exists (CON-30.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    /// 200: a document, a list, a file (CON-30.2).
    Ok,
    /// 201: an item was created; the body is its document (CON-30.2).
    Created,
    /// 202: a long export was accepted (CON-30.2).
    Accepted,
    /// 204: done, with no document to return (CON-30.2).
    NoContent,
    /// 304: the identity the request names is the current one (CON-29.6).
    NotModified,
    /// 503 of "not ready", always with no body and no `Retry-After` (ADM-6.1).
    NotReady,
    /// 302 of `GET /signin`, toward the identity provider (CON-30.3).
    ToIdentityProvider(RedirectAddress),
    /// 303 of `POST /signout`, toward the sign-out of the identity provider (CON-30.3).
    ToProviderSignOut(RedirectAddress),
}

impl Status {
    /// The status code.
    #[must_use]
    pub const fn code(&self) -> u16 {
        match self {
            Self::Ok => 200,
            Self::Created => 201,
            Self::Accepted => 202,
            Self::NoContent => 204,
            Self::NotModified => 304,
            Self::NotReady => 503,
            Self::ToIdentityProvider(_) => 302,
            Self::ToProviderSignOut(_) => 303,
        }
    }

    /// The address of a redirect.
    pub(crate) const fn location(&self) -> Option<&RedirectAddress> {
        match self {
            Self::ToIdentityProvider(address) | Self::ToProviderSignOut(address) => Some(address),
            _ => None,
        }
    }
}

/// The cache directive of an answer (CON-29.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Caching {
    /// `no-store`: every answer of `/api`, `/program`, `/downloads` and `/pieces`, and every
    /// error.
    NoStore,
    /// `public, max-age=31536000, immutable`: a file named by its hash or checksum.
    Immutable,
    /// `no-cache`: an entry document.
    Revalidate,
}

impl Caching {
    /// The value of `Cache-Control`.
    pub(crate) const fn header_value(self) -> &'static str {
        match self {
            Self::NoStore => "no-store",
            Self::Immutable => "public, max-age=31536000, immutable",
            Self::Revalidate => "no-cache",
        }
    }
}

/// A file served as it was built: its bytes, and the same bytes compressed at build time
/// with each coding it has (ADM-8.12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaticFile {
    /// The media type of the file.
    pub media_type: String,
    /// Its policy: [`ContentPolicy::Application`] for the entry document of the application,
    /// [`ContentPolicy::File`] for every other file (ADM-8.9).
    pub policy: ContentPolicy,
    /// Its bytes, not compressed.
    pub bytes: Vec<u8>,
    /// Its bytes in each coding it was compressed with.
    pub compressed: Vec<(ContentCoding, Vec<u8>)>,
}

/// The status code of 400, of the one failure not answered with the status of its class
/// (CON-45.7).
const BAD_REQUEST: u16 = 400;

/// The status of the error answer of a failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FailureStatus {
    /// The status ERR-2 gives its class (CON-30.1).
    OfClass,
    /// 400: `CYX_SIGN_TOKEN_INVALID` at `POST /backchannel-logout`, as `OpenID Connect
    /// Back-Channel Logout` 1.0 (2.8) requires (CON-45.7).
    BadRequest,
}

impl FailureStatus {
    /// The status code of the error answer of `failure`.
    pub(crate) fn code(self, failure: Failure) -> u16 {
        match self {
            Self::OfClass => failure.class().http_status(),
            Self::BadRequest => BAD_REQUEST,
        }
    }
}

/// The most messages of an event stream that wait to be written; a sender that sends one more
/// waits until the connection takes one.
const WAITING_MESSAGES: usize = 16;

/// What became of a message sent to an event stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    /// It is written to the connection after the messages sent before it.
    Queued,
    /// The answer has ended, because its connection closed: nothing more is written.
    Closed,
}

/// The half of an event stream a handler holds: each message it sends is written as it comes,
/// and the answer ends when it is dropped (CON-33.6).
#[derive(Debug)]
pub struct EventSender(mpsc::Sender<Vec<u8>>);

impl EventSender {
    /// Sends `message`, the bytes of one or more whole messages of the stream, waiting while
    /// [`WAITING_MESSAGES`] messages wait to be written. An empty message writes nothing.
    pub async fn send(&self, message: Vec<u8>) -> Delivery {
        if self.0.is_closed() {
            return Delivery::Closed;
        }
        if message.is_empty() {
            return Delivery::Queued;
        }
        match self.0.send(message).await {
            Ok(()) => Delivery::Queued,
            Err(_) => Delivery::Closed,
        }
    }
}

/// The body of an event stream (`text/event-stream`, CON-33.6): the messages its
/// [`EventSender`] sends, in order, until it is dropped.
#[derive(Debug)]
pub struct EventStream(mpsc::Receiver<Vec<u8>>);

impl EventStream {
    /// A new event stream, and the sender the handler keeps.
    #[must_use]
    pub fn channel() -> (EventSender, Self) {
        let (sender, receiver) = mpsc::channel(WAITING_MESSAGES);
        (EventSender(sender), Self(receiver))
    }

    /// The next message to write, or `None` once the sender is dropped and every message is
    /// written.
    pub(crate) fn poll_message(&mut self, context: &mut Context<'_>) -> Poll<Option<Vec<u8>>> {
        self.0.poll_recv(context)
    }
}

/// A stream is equal only to itself: no two streams share their messages.
impl PartialEq for EventStream {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

impl Eq for EventStream {}

/// The body of a file streamed to be saved (CON-67.7): its lines, written as its
/// [`EventSender`] sends them, never held whole; its media type and the name it is saved
/// under, given in `Content-Disposition: attachment`.
#[derive(Debug, PartialEq, Eq)]
pub struct Download {
    /// The media type, such as `application/x-ndjson`.
    pub(crate) media_type: String,
    /// The name of the file, of letters, digits, `-`, `_` and `.` only.
    pub(crate) file_name: String,
    /// The bytes, as they come.
    pub(crate) stream: EventStream,
}

impl Download {
    /// A new download of `media_type` saved as `file_name`, and the sender the handler keeps;
    /// `None` when `file_name` holds a character other than an ASCII letter, a digit, `-`, `_`
    /// or `.`, or is empty.
    #[must_use]
    pub fn channel(media_type: &str, file_name: &str) -> Option<(EventSender, Self)> {
        let plain = !file_name.is_empty()
            && file_name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'));
        if !plain {
            return None;
        }
        let (sender, stream) = EventStream::channel();
        Some((
            sender,
            Self {
                media_type: media_type.to_owned(),
                file_name: file_name.to_owned(),
                stream,
            },
        ))
    }
}

/// The body of an answer that succeeded.
#[derive(Debug, PartialEq, Eq)]
pub enum ReplyBody {
    /// No body.
    Empty,
    /// A JSON document (`application/json`), compressed with gzip from 1 KiB (CON-29.8).
    Json(Vec<u8>),
    /// A file, served in the coding the caller accepts (ADM-8.12).
    File(StaticFile),
    /// An event stream, never compressed, never stored (CON-33.6).
    EventStream(EventStream),
    /// A file streamed to be saved, never compressed, never stored (CON-67.7).
    Download(Download),
}

/// What a handler answers.
#[derive(Debug, PartialEq, Eq)]
pub struct Reply {
    /// The status, or the failure of the request (CON-30.1).
    pub(crate) outcome: Result<Status, Failure>,
    /// The status of the error answer of a failure.
    pub(crate) failure_status: FailureStatus,
    /// The body of an answer that succeeded.
    pub(crate) body: ReplyBody,
    /// The cache directive of an answer that succeeded; a failure is always `no-store`.
    pub(crate) caching: Caching,
    /// The cookies the answer sets or clears, in order.
    pub(crate) cookies: Vec<SetCookie>,
    /// The strong entity tag of the document of an answer that succeeded (CON-29.6).
    pub(crate) entity_tag: Option<EntityTag>,
    /// The findings of a refused document, whose first finding is the failure (CON-1.19).
    pub(crate) rejection: Option<Rejection>,
    /// The detail of a failure that carries one member besides its code (CON-13.9).
    pub(crate) detail: FailureDetail,
}

/// The member a failure answered by a handler carries besides its code (CON-13.9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FailureDetail {
    /// No such member.
    Nothing,
    /// `available_in`: the version that brings what was asked (CON-26.7, CON-62.5).
    AvailableIn(ReleaseVersion),
    /// `accepted`: the values that would have been accepted (CON-13.9).
    Accepted(Vec<String>),
}

impl Reply {
    /// The answer `status` with `body`, not stored by any cache.
    #[must_use]
    pub const fn new(status: Status, body: ReplyBody) -> Self {
        Self {
            outcome: Ok(status),
            failure_status: FailureStatus::OfClass,
            body,
            caching: Caching::NoStore,
            cookies: Vec::new(),
            entity_tag: None,
            rejection: None,
            detail: FailureDetail::Nothing,
        }
    }

    /// The error answer of `failure`, with the body of ERR-2.1 (CON-30.1).
    #[must_use]
    pub const fn failure(failure: Failure) -> Self {
        Self {
            outcome: Err(failure),
            failure_status: FailureStatus::OfClass,
            body: ReplyBody::Empty,
            caching: Caching::NoStore,
            cookies: Vec::new(),
            entity_tag: None,
            rejection: None,
            detail: FailureDetail::Nothing,
        }
    }

    /// The error answer `CYX_NOT_YET_AVAILABLE` of a request a handler answers in a later
    /// version, with that version in `available_in` (CON-26.7, CON-62.5).
    #[must_use]
    pub fn not_yet_available(version: ReleaseVersion) -> Self {
        let mut reply = Self::failure(Failure::new(ErrorCode::NOT_YET_AVAILABLE));
        reply.detail = FailureDetail::AvailableIn(version);
        reply
    }

    /// The error answer of `failure` with the values that would have been accepted in
    /// `accepted` (CON-13.9), such as the entries that use a library panel (CON-16.12).
    #[must_use]
    pub fn failure_accepting(failure: Failure, accepted: Vec<String>) -> Self {
        let mut reply = Self::failure(failure);
        reply.detail = FailureDetail::Accepted(accepted);
        reply
    }

    /// The error answer of the document refused with `rejection` (CON-1.19, CON-13.9): the code,
    /// the place, the accepted values and the limit of its first finding, with every finding
    /// in `findings` when it has more than one and the count of those left out in
    /// `findings_omitted`.
    #[must_use]
    pub fn rejection(rejection: Rejection) -> Self {
        let first = rejection.findings().as_slice().first().map(Finding::code);
        let mut reply = Self::failure(first.map_or_else(Failure::internal, Failure::new));
        reply.rejection = Some(rejection);
        reply
    }

    /// The error answer of `failure` at `POST /backchannel-logout` (CON-45.7): 400 for
    /// `CYX_SIGN_TOKEN_INVALID`, the one answer of that code that is not 401, with the body of
    /// CON-30.1 whose `status` is 400; any other failure answers the status of its class.
    #[must_use]
    pub fn back_channel_failure(failure: Failure) -> Self {
        let mut reply = Self::failure(failure);
        if failure == Failure::new(ErrorCode::SIGN_TOKEN_INVALID) {
            reply.failure_status = FailureStatus::BadRequest;
        }
        reply
    }

    /// The same answer with the cache directive `caching`; a failure keeps `no-store`.
    #[must_use]
    pub fn with_caching(mut self, caching: Caching) -> Self {
        if self.outcome.is_ok() {
            self.caching = caching;
        }
        self
    }

    /// The same answer, naming `identity` as the identity of its document: written as a
    /// strong `ETag` on a 200 and a 304 (CON-29.6). A failure keeps no identity.
    #[must_use]
    pub fn with_identity(self, identity: DocumentIdentity) -> Self {
        self.tagged(EntityTag::Identity(identity))
    }

    /// The same answer, with the number `state` as the strong entity tag of its document, such
    /// as the step of its sequence (CON-46.1): written as its `ETag`, the digits between quotes
    /// (`"0"`), on a 200 and a 304 (CON-29.6). A failure keeps no entity tag.
    #[must_use]
    pub fn with_entity_tag(self, state: u64) -> Self {
        self.tagged(EntityTag::Number(state))
    }

    /// The same answer with `entity_tag`, unless it is a failure.
    fn tagged(mut self, entity_tag: EntityTag) -> Self {
        if self.outcome.is_ok() {
            self.entity_tag = Some(entity_tag);
        }
        self
    }

    /// The same answer, also setting or clearing a cookie (ADM-8.5).
    #[must_use]
    pub fn with_cookie(mut self, cookie: SetCookie) -> Self {
        self.cookies.push(cookie);
        self
    }
}
