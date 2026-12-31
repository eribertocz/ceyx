//! A file streamed to be saved (CON-67.7): its lines written as the handler gives them, never held
//! whole, with its media type and the name it is saved under. What writes them is part of the
//! request: it runs in its course, and stops as soon as the answer is closed (STO-3.17).

use std::fmt;
use std::future::Future;
use std::pin::Pin;

use crate::event_stream::{EventSender, EventStream};

/// What writes the bytes of a download, to its end or until its answer is closed.
pub struct DownloadWork(Pin<Box<dyn Future<Output = ()> + Send>>);

impl DownloadWork {
    /// Runs it. It ends once every byte was given to the answer, or as soon as the answer is closed:
    /// what it was waiting for, as a read of the store, is given up, and nothing more begins.
    pub async fn run(self) {
        self.0.await;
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
    /// The value of `Content-Disposition`, which names the file.
    pub(crate) disposition: String,
    /// The bytes, as they come.
    stream: EventStream,
    /// What writes them.
    work: DownloadWork,
}

/// The `Content-Disposition` of a file saved as `name` (RFC 6266, EXP-6.5): every byte of `name`
/// that is not an ASCII letter, a digit, `-`, `_` or `.` is written `%XX` (RFC 8187).
fn disposition_of(name: &str) -> String {
    let ascii: String = name
        .chars()
        .map(|character| if character.is_ascii() { character } else { '_' })
        .collect();
    let mut encoded = String::new();
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.') {
            encoded.push(char::from(byte));
        } else {
            encoded.push('%');
            for digit in [byte >> 4, byte & 0xf] {
                encoded.extend(
                    char::from_digit(u32::from(digit), 16).map(|hex| hex.to_ascii_uppercase()),
                );
            }
        }
    }
    format!("attachment; filename=\"{ascii}\"; filename*=UTF-8''{encoded}")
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
        plain.then(|| {
            let disposition = format!("attachment; filename=\"{file_name}\"");
            Self::streamed(media_type, disposition, write)
        })
    }

    /// As [`Download::new`], for a file named after an item, by the rule of EXP-6.5: the name whole in
    /// `filename*` (RFC 6266), in UTF-8, and in `filename` with `_` in place of each character that is
    /// not ASCII. `None` when `file_name` holds a character other than a letter or a digit of any
    /// script, a space, `-`, `_` or `.`, or is empty.
    #[must_use]
    pub fn named<Work>(
        media_type: &str,
        file_name: &str,
        write: impl FnOnce(EventSender) -> Work,
    ) -> Option<Self>
    where
        Work: Future<Output = ()> + Send + 'static,
    {
        let clean = !file_name.is_empty()
            && file_name.chars().all(|character| {
                character.is_alphanumeric() || matches!(character, ' ' | '-' | '_' | '.')
            });
        clean.then(|| Self::streamed(media_type, disposition_of(file_name), write))
    }

    /// The download of `media_type` with the `Content-Disposition` `disposition`.
    fn streamed<Work>(
        media_type: &str,
        disposition: String,
        write: impl FnOnce(EventSender) -> Work,
    ) -> Self
    where
        Work: Future<Output = ()> + Send + 'static,
    {
        let (sender, stream) = EventStream::channel();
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
        Self {
            media_type: media_type.to_owned(),
            disposition,
            stream,
            work: DownloadWork(Box::pin(work)),
        }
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
