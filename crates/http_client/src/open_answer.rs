//! An answer read as it arrives, within the limit of its call and without a silence longer than
//! that of PRF-4.5.

use std::fmt;
use std::future::{Future, poll_fn};
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::task::Poll;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, Sleep};
use hyper::body::{Body, Incoming};

use crate::answer::Headers;
use crate::outcome::OutboundFailure;

/// The longest an open answer may bring no byte (PRF-4.5).
const LONGEST_SILENCE: Duration = Duration::from_secs(30);

/// The answer of a neighbor whose body is still arriving. Dropping it closes the call.
pub struct OpenAnswer {
    /// The status code.
    status: u16,
    /// The headers.
    headers: Headers,
    /// The body.
    reading: Reading,
}

/// The body of an answer that is arriving, and what ends it.
pub(crate) struct Reading {
    /// The body.
    body: Incoming,
    /// How many more bytes it may bring.
    bytes_left: u64,
    /// The clock its silences count on.
    clock: Arc<dyn Clock>,
    /// The end of the limit of the call.
    limit: Sleep,
}

impl Reading {
    /// The body `body`, of at most `maximum_answer_bytes` bytes, whose silences count on `clock`
    /// and whose call ends with `limit`.
    pub(crate) fn new(
        body: Incoming,
        maximum_answer_bytes: u64,
        clock: Arc<dyn Clock>,
        limit: Sleep,
    ) -> Self {
        Self {
            body,
            bytes_left: maximum_answer_bytes,
            clock,
            limit,
        }
    }

    /// The next bytes of the body, `None` at its end.
    async fn next(&mut self) -> Result<Option<Vec<u8>>, OutboundFailure> {
        let mut silence = self.clock.sleep(LONGEST_SILENCE);
        loop {
            let body = &mut self.body;
            let frame = poll_fn(|context| Pin::new(&mut *body).poll_frame(context));
            let frame = before(&mut self.limit, before(&mut silence, frame))
                .await
                .ok_or(OutboundFailure::TimedOut)?
                .ok_or(OutboundFailure::Silent)?;
            let Some(frame) = frame else {
                return Ok(None);
            };
            let frame = frame.map_err(|_| OutboundFailure::Broken)?;
            // A frame of trailers, or an empty one, brings no byte.
            let Some(data) = frame.into_data().ok().filter(|data| !data.is_empty()) else {
                continue;
            };
            let length = u64::try_from(data.len()).unwrap_or(u64::MAX);
            self.bytes_left = self
                .bytes_left
                .checked_sub(length)
                .ok_or(OutboundFailure::AnswerTooLarge)?;
            return Ok(Some(data.to_vec()));
        }
    }
}

impl OpenAnswer {
    /// The answer of these parts.
    pub(crate) const fn new(status: u16, headers: Headers, reading: Reading) -> Self {
        Self {
            status,
            headers,
            reading,
        }
    }

    /// The status code.
    #[must_use]
    pub const fn status(&self) -> u16 {
        self.status
    }

    /// The value of the first header `name`, given in lowercase; `None` when there is none.
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&[u8]> {
        let mut headers = self.headers.iter();
        headers.find_map(|(found, value)| (found == name).then_some(value.as_slice()))
    }

    /// The next bytes of the body, at least one; `None` at its end.
    ///
    /// # Errors
    ///
    /// The [`OutboundFailure`] that ended the answer: the limit of the call passed, no byte came
    /// for the time of PRF-4.5, the connection was cut, or the body passed its maximum.
    pub async fn next(&mut self) -> Result<Option<Vec<u8>>, OutboundFailure> {
        self.reading.next().await
    }

    /// The rest of the body, read to its end.
    ///
    /// # Errors
    ///
    /// As [`OpenAnswer::next`].
    pub async fn read_whole(mut self) -> Result<Vec<u8>, OutboundFailure> {
        let mut whole = Vec::new();
        while let Some(bytes) = self.next().await? {
            whole.extend_from_slice(&bytes);
        }
        Ok(whole)
    }
}

impl fmt::Debug for OpenAnswer {
    /// Only the status: never a header or the body (ENG-3.10).
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OpenAnswer")
            .field("status", &self.status)
            .finish_non_exhaustive()
    }
}

/// What `work` gives, or `None` when `limit` ends first. The work wins a tie, as in
/// [`within`](ceyx_clock_and_randomness::within).
pub(crate) async fn before<T>(
    limit: &mut Sleep,
    work: impl Future<Output = T> + Send,
) -> Option<T> {
    let mut work = pin!(work);
    poll_fn(|context| {
        if let Poll::Ready(value) = work.as_mut().poll(context) {
            return Poll::Ready(Some(value));
        }
        Pin::new(&mut *limit).poll(context).map(|()| None)
    })
    .await
}
