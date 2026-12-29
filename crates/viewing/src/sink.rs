//! Where the frames of a call go.

use std::future::Future;
use std::pin::Pin;

use ceyx_contracts::frames::Frame;

/// What became of a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
    /// It is written after the frames sent before it.
    Queued,
    /// The browser closed the call: nothing more is written, and what the call asked is cancelled
    /// (CON-9.5).
    Closed,
}

/// The future of a frame sent.
pub type SinkFuture<'a> = Pin<Box<dyn Future<Output = Sent> + Send + 'a>>;

/// Takes the frames of one call, in the order they are written.
pub trait FrameSink: Send + Sync {
    /// Sends `frame`, waiting while the connection takes no more.
    fn send(&self, frame: Frame) -> SinkFuture<'_>;
}
