//! The handler of the routes of an opening.

use std::pin::Pin;
use std::sync::Arc;

use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{Uuid, write_opening};
use ceyx_http_server::{
    ContentPolicy, Delivery, FoundRoute, FrameSender, Frames, Handler, HttpMethod, InboundRequest,
    Reply, ReplyBody, ReplyFuture, RequestHead, StaticFile, Status,
};
use ceyx_viewing::{
    AcceptedCall, CallName, FrameSink, Reader, Sent, SinkFuture, Viewing, ViewingFailure,
};

use super::body::{read_call, read_open};
use crate::sign_in::query::percent_decoded;

/// The routes of an opening, by their method and their pattern (CON-27.1).
pub const VIEWING_ROUTES: [(HttpMethod, &str); 5] = [
    (HttpMethod::Post, "/api/v1/opens"),
    (HttpMethod::Delete, "/api/v1/opens/{open}"),
    (HttpMethod::Post, "/api/v1/opens/{open}/panels"),
    (
        HttpMethod::Delete,
        "/api/v1/opens/{open}/calls/{call}/asks/{ask}",
    ),
    (HttpMethod::Get, "/api/v1/opens/{open}/receipt"),
];

/// The header in which the browser names a call (CON-32.1).
const CALL_HEADER: &str = "Ceyx-Call";

/// The media type of a signed text, a compact JWS (RFC 7515, 9.2.1).
const SIGNED_MEDIA_TYPE: &str = "application/jose";

/// The future of the reader of a request.
pub type ReaderFuture<'request> =
    Pin<Box<dyn Future<Output = Result<Reader, Failure>> + Send + 'request>>;

/// Who asks, which the composition root gives from the session of the request (SGN-4.5).
pub trait Readers: Send + Sync {
    /// The reader of the valid session of `head`, in the request `request_id`.
    ///
    /// # Errors
    ///
    /// `not_signed_in` without a valid session; the failure of storage.
    fn reader_of<'request>(
        &'request self,
        head: &'request RequestHead,
        request_id: Uuid,
    ) -> ReaderFuture<'request>;
}

/// The handler of the routes of an opening.
pub struct ViewingRoutes {
    /// What answers.
    viewing: Arc<dyn Viewing>,
    /// Who asks.
    readers: Arc<dyn Readers>,
}

/// The frames of a call, written on its answer.
struct Written(FrameSender);

impl FrameSink for Written {
    fn send(&self, frame: ceyx_contracts::frames::Frame) -> SinkFuture<'_> {
        Box::pin(async move {
            match self.0.send(frame).await {
                Delivery::Queued => Sent::Queued,
                Delivery::Closed => Sent::Closed,
            }
        })
    }
}

/// The segment of the path of `target` at `from_end` segments from its end, 0 the last, decoded; empty
/// for one that is not text, which names nothing.
fn segment(target: &str, from_end: usize) -> String {
    let path = target.split('?').next().unwrap_or_default();
    let found = path.rsplit('/').nth(from_end);
    found.and_then(percent_decoded).unwrap_or_default()
}

/// The answer that says `failure`: with its code when it is a neighbor's (CON-13.5).
fn refused(failure: ViewingFailure, request_id: &Uuid) -> Reply {
    match failure {
        ViewingFailure::Ceyx(failure) => Reply::failure(failure),
        failure => Reply::error_document(failure.document(request_id)),
    }
}

/// The framed answers of `call` (CON-32.1).
fn framed(call: AcceptedCall) -> Reply {
    let frames = Frames::new(|sender| async move { call.run(&Written(sender)).await });
    Reply::new(Status::Ok, ReplyBody::Frames(frames))
}

impl ViewingRoutes {
    /// The handler of what `viewing` answers to the readers `readers` knows.
    #[must_use]
    pub const fn new(viewing: Arc<dyn Viewing>, readers: Arc<dyn Readers>) -> Self {
        Self { viewing, readers }
    }

    /// The answer to `request`, or the one that refuses it.
    async fn answer(&self, request: InboundRequest) -> Result<Reply, Reply> {
        let internal = || Reply::failure(Failure::internal());
        let FoundRoute::Route(route) = &request.route else {
            return Err(internal());
        };
        let (method, pattern) = (route.method, route.pattern.as_str().to_owned());
        let request_id = request.request_id.hyphenated().to_string();
        let request_id = Uuid::parse(&request_id).ok_or_else(internal)?;
        let reader = self.readers.reader_of(&request.head, request_id.clone());
        let reader = reader.await.map_err(Reply::failure)?;
        let target = request.head.target.clone();
        let refused = |failure| refused(failure, &request_id);
        let done = Reply::new(Status::NoContent, ReplyBody::Empty);
        match (method, pattern.as_str().trim_start_matches("/api/v1/opens")) {
            (HttpMethod::Post, "") => {
                let asked = read_open(request).await?;
                let opened = self.viewing.open(&reader, asked).await.map_err(refused)?;
                let body = canonical_bytes(&write_opening(&opened));
                Ok(Reply::new(Status::Created, ReplyBody::Json(body)))
            }
            (HttpMethod::Post, "/{open}/panels") => self.call(&reader, request).await,
            (HttpMethod::Delete, "/{open}") => {
                let closed = self.viewing.close(&reader, &segment(&target, 0)).await;
                closed.map(|()| done).map_err(refused)
            }
            (HttpMethod::Delete, "/{open}/calls/{call}/asks/{ask}") => {
                let (open, ask) = (segment(&target, 4), segment(&target, 0));
                // A name no call has names none: there is nothing to cancel.
                if let Some(call) = CallName::new(&segment(&target, 2)) {
                    let cancelled = self.viewing.cancel(&reader, &open, &call, &ask);
                    cancelled.await.map_err(refused)?;
                }
                Ok(done)
            }
            (HttpMethod::Get, "/{open}/receipt") => {
                let summary = self.viewing.summary(&reader, &segment(&target, 1)).await;
                Ok(signed(summary.map_err(refused)?.0))
            }
            _ => Err(internal()),
        }
    }

    /// The framed answers of the panel call `request` of `reader`.
    async fn call(&self, reader: &Reader, request: InboundRequest) -> Result<Reply, Reply> {
        let name = request.head.only_value(CALL_HEADER);
        let name = name.and_then(|name| CallName::new(std::str::from_utf8(name).ok()?));
        let missing = || Reply::failure(Failure::new(ErrorCode::HTTP_HEADER_MISSING));
        let name = name.ok_or_else(missing)?;
        let open = segment(&request.head.target, 1);
        let asked = read_call(request).await?;
        if asked.open != open {
            let other = Failure::new(ErrorCode::VIEW_OPEN_NOT_FOUND);
            return Err(Reply::failure(other));
        }
        let call = self.viewing.call(reader, name, asked).await;
        call.map(framed)
            .map_err(|failure| refused(failure, &reader.request_id))
    }
}

/// The signed text `jws`, as it is (RCT-4.4).
fn signed(jws: String) -> Reply {
    let file = StaticFile {
        media_type: SIGNED_MEDIA_TYPE.to_owned(),
        policy: ContentPolicy::Application,
        bytes: jws.into_bytes(),
        compressed: Vec::new(),
    };
    Reply::new(Status::Ok, ReplyBody::File(file))
}

impl Handler for ViewingRoutes {
    fn handle(&self, request: InboundRequest) -> ReplyFuture<'_> {
        Box::pin(async move { self.answer(request).await.unwrap_or_else(|refusal| refusal) })
    }
}
