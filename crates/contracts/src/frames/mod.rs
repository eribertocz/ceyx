//! The frames of a panel call (CON-32): one response carries the answers of every ask, each as
//! soon as it is ready.
//!
//! [`CallFrames`] writes them: it keeps the order the frames of an ask have (CON-32.3), so that what
//! it gives is always a call the browser reads. A [`Frame`] is its header and its payload, and the
//! rows of a stream go into one without a copy, unless they are over 1 MiB and need several.
//!
//! The browser reads them with the reader of its own module Contracts; both are tested with the
//! same bytes.

mod answer;
mod call;
mod frame;

pub use answer::{ResultHead, ResultTail, StreamPart, StreamState, VerifiedTail};
pub use call::{CallFrames, FrameRefusal, MOST_ASKS, MOST_JSON_BYTES, MOST_OPEN_STREAMS};
pub use frame::{AskPosition, FRAME_HEADER_BYTES, Frame, FrameKind, MOST_PAYLOAD_BYTES};

#[cfg(test)]
mod tests;
