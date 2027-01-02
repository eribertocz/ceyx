//! The framed answers of a panel call (CON-32.1): written as they complete, by what answers them,
//! which is part of the request. When the browser closes the answer it stops where it is, and what it
//! asked is cancelled (CON-9.5).

use ceyx_contracts::frames::Frame;

use crate::download::DownloadWork;
use crate::event_stream::{Delivery, EventSender, EventStream};

/// The media type of the framed answers (CON-32.1).
pub(crate) const FRAMES_MEDIA_TYPE: &str = "application/vnd.ceyx.frames";

/// The most frames of a call that wait to be written: a frame may hold 1 MiB, and a call waits for its
/// browser instead of holding its rows (CON-10.2).
const WAITING_FRAMES: usize = 2;

/// The half of the framed answers that what answers them holds.
#[derive(Debug)]
pub struct FrameSender(EventSender);

impl FrameSender {
    /// Writes `frame` after those before it, waiting while the connection takes no more.
    pub async fn send(&self, frame: Frame) -> Delivery {
        let mut bytes = frame.header().to_vec();
        bytes.append(&mut frame.into_payload());
        self.0.send(bytes).await
    }
}

/// The body of the framed answers of a panel call.
#[derive(Debug, PartialEq, Eq)]
pub struct Frames {
    /// The frames, as they come.
    stream: EventStream,
    /// What writes them.
    work: DownloadWork,
}

impl Frames {
    /// The framed answers that `write` gives to the sender. The server runs it once it answers, as part
    /// of the request, and drops it as soon as the answer is closed.
    #[must_use]
    pub fn new<Work>(write: impl FnOnce(FrameSender) -> Work) -> Self
    where
        Work: Future<Output = ()> + Send + 'static,
    {
        let (stream, work) =
            DownloadWork::writing(WAITING_FRAMES, |sender| write(FrameSender(sender)));
        Self { stream, work }
    }

    /// Holds `place` until the last frame was written, or the answer was closed before.
    pub(crate) fn hold(&mut self, place: impl Send + Sync + 'static) {
        self.stream.hold(place);
    }

    /// The bytes and what writes them, as the server takes them.
    #[must_use]
    pub fn into_course(self) -> (EventStream, DownloadWork) {
        (self.stream, self.work)
    }
}
