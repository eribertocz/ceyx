//! A file streamed to be saved (CON-67.7): its lines written as the handler gives them, never held
//! whole, with its media type and the name it is saved under. What writes them is part of the
//! request: it runs in its course, and stops as soon as the answer is closed (STO-3.17).

use std::fmt;
use std::future::Future;
use std::pin::Pin;

use crate::event_stream::{EventSender, EventStream, WAITING_MESSAGES};

/// What writes the bytes of a download or the frames of a panel call, to its end or until its answer is closed.
pub struct DownloadWork(Pin<Box<dyn Future<Output = ()> + Send>>);

impl DownloadWork {
    /// Runs it. It ends once every byte was given to the answer, or as soon as the answer is closed:
    /// what it was waiting for, as a read of the store, is given up, and nothing more begins.
    pub async fn run(self) {
        self.0.await;
    }

    /// The bytes that `write` gives to the sender, of which at most `waiting` messages wait to be
    /// written, and the work that writes them while the answer is open.
    pub(crate) fn writing<Work>(
        waiting: usize,
        write: impl FnOnce(EventSender) -> Work,
    ) -> (EventStream, Self)
    where
        Work: Future<Output = ()> + Send + 'static,
    {
        let (sender, stream) = EventStream::holding(waiting);
        let answer = sender.again();
        let writing = write(sender);
        let work = async move {
            // The answer is looked at first, so that nothing begins once it is closed.
            tokio::select! {
                biased;
                () = answer.closed() => {}
                () = writing => {}
            }
        };
        (stream, Self(Box::pin(work)))
    }
}

/// Nothing is told of what it does.
impl fmt::Debug for DownloadWork {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("DownloadWork")
    }
}

/// A work is equal only to itself.
impl PartialEq for DownloadWork {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

impl Eq for DownloadWork {}

/// The body of a file streamed to be saved (CON-67.7): its lines, written as its work gives them,
/// never held whole; its media type and the name it is saved under, given in
/// `Content-Disposition: attachment`.
#[derive(Debug, PartialEq, Eq)]
pub struct Download {
    /// The media type, such as `application/x-ndjson`.
    pub(crate) media_type: String,
    /// The name of the file, of letters, digits, `-`, `_` and `.` only.
    pub(crate) file_name: String,
    /// The bytes, as they come.
    stream: EventStream,
    /// What writes them.
    work: DownloadWork,
}

impl Download {
    /// A new download of `media_type` saved as `file_name`, whose bytes `write` gives to the sender;
    /// `None` when `file_name` holds a character other than an ASCII letter, a digit, `-`, `_` or
    /// `.`, or is empty. The server runs `write` once it answers, as part of the request, which is in
    /// course until it ends, and drops it as soon as the answer is closed (STO-3.17).
    #[must_use]
    pub fn new<Work>(
        media_type: &str,
        file_name: &str,
        write: impl FnOnce(EventSender) -> Work,
    ) -> Option<Self>
    where
        Work: Future<Output = ()> + Send + 'static,
    {
        let plain = !file_name.is_empty()
            && file_name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'));
        if !plain {
            return None;
        }
        let (stream, work) = DownloadWork::writing(WAITING_MESSAGES, write);
        Some(Self {
            media_type: media_type.to_owned(),
            file_name: file_name.to_owned(),
            stream,
            work,
        })
    }

    /// Holds `place` until its last byte was written, or its answer was closed before.
    pub(crate) fn hold(&mut self, place: impl Send + Sync + 'static) {
        self.stream.hold(place);
    }

    /// The bytes and what writes them, as the server takes them.
    #[must_use]
    pub fn into_course(self) -> (EventStream, DownloadWork) {
        (self.stream, self.work)
    }
}
