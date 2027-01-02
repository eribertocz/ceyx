//! The bytes of an answer that a handler sends as they come: an event stream (CON-33.6), or the lines
//! of a download (CON-67.7), or the frames of a panel call (CON-32.1).

use std::fmt;
use std::task::{Context, Poll};

use tokio::sync::mpsc;

/// The most messages of an event stream, or of a download, that wait to be written; a sender that sends one more
/// waits until the connection takes one.
pub(crate) const WAITING_MESSAGES: usize = 16;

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
    /// Another sender of the same answer, which ends when both are dropped.
    pub(crate) fn again(&self) -> Self {
        Self(self.0.clone())
    }

    /// Waits until the answer has ended, because its connection closed or its client left it.
    pub(crate) async fn closed(&self) {
        self.0.closed().await;
    }

    /// Sends `message`, the bytes of one or more whole messages of the stream, waiting while
    /// as many messages as the answer holds wait to be written. An empty message writes nothing.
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
pub struct EventStream {
    /// The messages.
    messages: mpsc::Receiver<Vec<u8>>,
    /// What is held while the answer is written.
    places: Vec<Place>,
}

/// What an answer holds until it was written or closed, given up when it is dropped.
struct Place {
    /// What gives it up.
    _held: Box<dyn Send + Sync>,
}

/// Nothing is told of what it is.
impl fmt::Debug for Place {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Place")
    }
}

impl EventStream {
    /// A new event stream, and the sender the handler keeps.
    #[must_use]
    pub fn channel() -> (EventSender, Self) {
        Self::holding(WAITING_MESSAGES)
    }

    /// As [`Self::channel`], where at most `messages` messages wait to be written.
    pub(crate) fn holding(messages: usize) -> (EventSender, Self) {
        let (sender, receiver) = mpsc::channel(messages);
        let stream = Self {
            messages: receiver,
            places: Vec::new(),
        };
        (EventSender(sender), stream)
    }

    /// Holds `place` until every message was written, or the answer was closed before.
    pub(crate) fn hold(&mut self, place: impl Send + Sync + 'static) {
        self.places.push(Place {
            _held: Box::new(place),
        });
    }

    /// The next message, or `None` once the sender is dropped and every message was given: what a
    /// client of the answer receives.
    pub async fn next(&mut self) -> Option<Vec<u8>> {
        self.messages.recv().await
    }

    /// The next message to write, or `None` once the sender is dropped and every message is
    /// written.
    pub(crate) fn poll_message(&mut self, context: &mut Context<'_>) -> Poll<Option<Vec<u8>>> {
        self.messages.poll_recv(context)
    }
}

/// A stream is equal only to itself: no two streams share their messages.
impl PartialEq for EventStream {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

impl Eq for EventStream {}
