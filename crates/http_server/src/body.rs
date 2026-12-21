//! The body of a request (CON-26.3): read only when its route asks for it, after its own
//! checks (CON-26.8, step 6), and refused as soon as it is over its limit.

use std::future::poll_fn;
use std::pin::Pin;

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_text::normalization::is_nfc;
use hyper::body::{Body, Incoming};

use crate::request::RequestHead;

/// The largest request body, in bytes: 4 MiB (CON-26.3).
const LARGEST_BODY: u64 = 4 * 1_024 * 1_024;

/// The header of the media type of a body.
const CONTENT_TYPE_HEADER: &str = "Content-Type";

/// The media type of a JSON body (CON-26.3).
const JSON_MEDIA_TYPE: &[u8] = b"application/json";

/// The media type of the file of an import (EXP-7.8).
const ZIP_MEDIA_TYPE: &[u8] = b"application/zip";

/// The largest file of an import: 20 MB, not the 4 MiB of other bodies (EXP-7.4, EXP-7.8).
const LARGEST_IMPORT: u64 = 20_000_000;

/// The one parameter a JSON media type may carry (RFC 8259, 11: it has no other).
const UTF_8_PARAMETER: &[u8] = b"charset=utf-8";

/// The most bytes a route reads of a body: 4 MiB, or the limit of its contract when smaller
/// (CON-26.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BodyLimit(u64);

impl BodyLimit {
    /// The limit of every route: 4 MiB.
    pub const LARGEST: Self = Self(LARGEST_BODY);

    /// The limit of `bytes`, or `None` when it is 0 or over 4 MiB.
    #[must_use]
    pub const fn new(bytes: u64) -> Option<Self> {
        if bytes == 0 || bytes > LARGEST_BODY {
            None
        } else {
            Some(Self(bytes))
        }
    }

    /// The limit, in bytes.
    #[must_use]
    pub const fn bytes(self) -> u64 {
        self.0
    }
}

/// Where the bytes of a body come from.
#[derive(Debug)]
enum Source {
    /// The connection.
    Incoming(Incoming),
    /// Bytes already in memory.
    Bytes(Vec<u8>),
}

/// The body of a request, not read yet.
#[derive(Debug)]
pub struct RequestBody(Source);

impl RequestBody {
    /// The body that `incoming` brings from the connection.
    pub(crate) const fn incoming(incoming: Incoming) -> Self {
        Self(Source::Incoming(incoming))
    }

    /// A body of `bytes`, already received.
    #[must_use]
    pub const fn from_bytes(bytes: Vec<u8>) -> Self {
        Self(Source::Bytes(bytes))
    }

    /// The bytes of the body, at most `limit`.
    ///
    /// # Errors
    ///
    /// `CYX_HTTP_BODY_TOO_LARGE` when the body declares more than `limit` or brings more:
    /// nothing more is read (CON-26.3, CON-1.13). `CYX_HTTP_BODY_INVALID` when the
    /// connection ends before the body does.
    pub async fn read(self, limit: BodyLimit) -> Result<Vec<u8>, Failure> {
        let too_large = || Failure::new(ErrorCode::HTTP_BODY_TOO_LARGE);
        let over = |length: usize| u64::try_from(length).map_or(true, |length| length > limit.0);
        let mut incoming = match self.0 {
            Source::Bytes(bytes) if over(bytes.len()) => return Err(too_large()),
            Source::Bytes(bytes) => return Ok(bytes),
            Source::Incoming(incoming) => incoming,
        };
        if incoming.size_hint().lower() > limit.0 {
            return Err(too_large());
        }
        let mut bytes = Vec::new();
        while let Some(frame) = poll_fn(|context| Pin::new(&mut incoming).poll_frame(context)).await
        {
            let frame = frame.map_err(|_| Failure::new(ErrorCode::HTTP_BODY_INVALID))?;
            if let Ok(data) = frame.into_data() {
                bytes.extend_from_slice(&data);
                if over(bytes.len()) {
                    return Err(too_large());
                }
            }
        }
        Ok(bytes)
    }

    /// The text of the JSON body of the request of `head`, at most `limit`: its media type is
    /// `application/json`, its bytes UTF-8 and its text in NFC. Reading it as a document of
    /// its contract is the route's (CON-1).
    ///
    /// # Errors
    ///
    /// `CYX_HTTP_BODY_INVALID` when the request has another media type, or when the body is
    /// not UTF-8 or not in NFC; the errors of [`Self::read`].
    pub async fn read_json(self, head: &RequestHead, limit: BodyLimit) -> Result<String, Failure> {
        let invalid = || Failure::new(ErrorCode::HTTP_BODY_INVALID);
        if !head
            .only_value(CONTENT_TYPE_HEADER)
            .is_some_and(is_json_media_type)
        {
            return Err(invalid());
        }
        let text = String::from_utf8(self.read(limit).await?).map_err(|_| invalid())?;
        if is_nfc(&text) {
            Ok(text)
        } else {
            Err(invalid())
        }
    }
}

impl RequestBody {
    /// The bytes of the file of an import, the body of `POST /entries` with `way=import`
    /// (EXP-7.8): its media type is `application/zip`, and it is at most 20 MB.
    ///
    /// # Errors
    ///
    /// `CYX_HTTP_BODY_INVALID` when the request has another media type, or the connection ends
    /// before the body does; `CYX_EXP_IMPORT_TOO_LARGE` when the body declares or brings more
    /// than 20 MB, before it is read further (EXP-7.8).
    pub async fn read_import_file(self, head: &RequestHead) -> Result<Vec<u8>, Failure> {
        let is_zip = head
            .only_value(CONTENT_TYPE_HEADER)
            .is_some_and(|value| value.trim_ascii().eq_ignore_ascii_case(ZIP_MEDIA_TYPE));
        if !is_zip {
            return Err(Failure::new(ErrorCode::HTTP_BODY_INVALID));
        }
        self.read(BodyLimit(LARGEST_IMPORT))
            .await
            .map_err(|failure| {
                if failure.code_text() == ErrorCode::HTTP_BODY_TOO_LARGE.as_str() {
                    Failure::new(ErrorCode::EXP_IMPORT_TOO_LARGE)
                } else {
                    failure
                }
            })
    }
}

/// Whether `value` is `application/json`, alone or with `charset=utf-8`, without regard to
/// ASCII case (RFC 9110, 8.3.1).
fn is_json_media_type(value: &[u8]) -> bool {
    let mut parts = value.split(|byte| *byte == b';').map(<[u8]>::trim_ascii);
    let media_type_matches = parts
        .next()
        .is_some_and(|media_type| media_type.eq_ignore_ascii_case(JSON_MEDIA_TYPE));
    media_type_matches
        && parts.all(|parameter| {
            parameter.eq_ignore_ascii_case(UTF_8_PARAMETER)
                || parameter.eq_ignore_ascii_case(b"charset=\"utf-8\"")
        })
}
