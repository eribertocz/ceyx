//! A file streamed to be saved (CON-67.7): its lines written as the handler sends them, never
//! held whole, with its media type and the name it is saved under.

use crate::reply::{EventSender, EventStream};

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
