//! The messages of an Arrow stream, cut out of bytes that arrive cut anywhere.
//!
//! In the encapsulated form of the Arrow columnar format, a message is the continuation marker, the
//! length of its metadata in four bytes, little-endian, the metadata and the body, whose length the
//! metadata says. The end marker is a continuation marker with the length zero.

use std::fmt;

use arrow::ipc::root_as_message;

use crate::refusal::StreamRefusal;

/// The most bytes of one message: the memory a request may use (PRF-3.2). A stream is held one
/// message at a time, so this bounds the memory of a result of any size (PRF-3.1).
pub const MOST_MESSAGE_BYTES: usize = 32 * 1_024 * 1_024;

/// The marker each message starts with.
const CONTINUATION: [u8; 4] = [0xFF; 4];

/// The bytes before the metadata: the marker and the length.
const PREFIX_BYTES: usize = 8;

/// A whole message of a stream, not yet read. Its `Debug` shows no byte (ENG-3.10).
#[derive(Clone, PartialEq, Eq)]
pub struct StreamMessage(pub(crate) Vec<u8>);

impl fmt::Debug for StreamMessage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StreamMessage")
            .field("bytes", &self.0.len())
            .finish()
    }
}

/// What the next bytes complete.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Awaited {
    /// The marker and the length.
    Prefix,
    /// The metadata.
    Metadata,
    /// The body.
    Body,
    /// Nothing: the end marker arrived.
    Nothing,
}

/// Cuts the bytes of one stream into its messages. It holds at most one message, of at most
/// [`MOST_MESSAGE_BYTES`].
pub struct StreamMessages {
    /// The bytes of the message that is not whole.
    held: Vec<u8>,
    /// The length `held` has when what is awaited is whole.
    needed: usize,
    /// What the next bytes complete.
    awaited: Awaited,
}

impl Default for StreamMessages {
    fn default() -> Self {
        Self {
            held: Vec::new(),
            needed: PREFIX_BYTES,
            awaited: Awaited::Prefix,
        }
    }
}

impl StreamMessages {
    /// Takes from `bytes`, the next ones of the stream, those of the next message, and gives it once
    /// it is whole; `None` when every byte was taken and it is not.
    ///
    /// # Errors
    ///
    /// [`StreamRefusal::NotArrow`] when the bytes are not those of a stream, one byte after the end
    /// marker included, and [`StreamRefusal::MessageTooLarge`] as soon as the metadata of a message
    /// says that its body is.
    pub fn next(&mut self, bytes: &mut &[u8]) -> Result<Option<StreamMessage>, StreamRefusal> {
        while !bytes.is_empty() {
            if self.awaited == Awaited::Nothing {
                return Err(StreamRefusal::NotArrow);
            }
            let taken = bytes.len().min(self.needed - self.held.len());
            let (now, later) = bytes.split_at(taken);
            self.held.extend_from_slice(now);
            *bytes = later;
            if self.held.len() == self.needed && self.complete()? {
                self.needed = PREFIX_BYTES;
                self.awaited = Awaited::Prefix;
                return Ok(Some(StreamMessage(std::mem::take(&mut self.held))));
            }
        }
        Ok(None)
    }

    /// Whether the end marker arrived, and nothing after it.
    #[must_use]
    pub fn is_ended(&self) -> bool {
        self.awaited == Awaited::Nothing
    }

    /// The bytes of memory it holds: never those of more than one message (PRF-3.1).
    #[must_use]
    pub fn held_bytes(&self) -> usize {
        self.held.capacity()
    }

    /// Goes on to what follows the part that is whole; `true` when the message is.
    fn complete(&mut self) -> Result<bool, StreamRefusal> {
        let following = match self.awaited {
            Awaited::Prefix => {
                let length = metadata_length(&self.held)?;
                if length == 0 {
                    self.awaited = Awaited::Nothing;
                    self.held = Vec::new();
                    return Ok(false);
                }
                self.awaited = Awaited::Metadata;
                length
            }
            Awaited::Metadata => {
                self.awaited = Awaited::Body;
                body_length(self.held.get(PREFIX_BYTES..).unwrap_or_default())?
            }
            Awaited::Body | Awaited::Nothing => 0,
        };
        self.needed = self
            .needed
            .checked_add(following)
            .filter(|needed| *needed <= MOST_MESSAGE_BYTES)
            .ok_or(StreamRefusal::MessageTooLarge)?;
        self.held.reserve_exact(following);
        Ok(self.awaited == Awaited::Body && following == 0)
    }
}

/// The length of the metadata that the marker and the length of `prefix` announce.
fn metadata_length(prefix: &[u8]) -> Result<usize, StreamRefusal> {
    let (marker, length) = prefix.split_at_checked(4).ok_or(StreamRefusal::NotArrow)?;
    let length = <[u8; 4]>::try_from(length).map_err(|_| StreamRefusal::NotArrow)?;
    if marker != CONTINUATION {
        return Err(StreamRefusal::NotArrow);
    }
    // Metadata says of each column where its values are: none is as long as a whole message may be.
    usize::try_from(i32::from_le_bytes(length))
        .ok()
        .filter(|length| *length < MOST_MESSAGE_BYTES)
        .ok_or(StreamRefusal::NotArrow)
}

/// The length of the body that `metadata` announces.
fn body_length(metadata: &[u8]) -> Result<usize, StreamRefusal> {
    let message = root_as_message(metadata).map_err(|_| StreamRefusal::NotArrow)?;
    usize::try_from(message.bodyLength()).map_err(|_| StreamRefusal::NotArrow)
}
