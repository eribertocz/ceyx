//! Arrow (8.5, number 8): the door of the Arrow library: reading results.
//!
//! A result travels as an Arrow stream (CON-10.2) and is read as it passes, never held whole
//! (PRF-3.1). This crate gives its form to the modules above it, in two steps, so that the first
//! one, which only copies bytes, can run where the bytes arrive, and the second one on a worker:
//!
//! - [`StreamMessages`]: cuts the bytes of one stream into its [`StreamMessage`]s and says whether
//!   its end marker arrived.
//! - [`ResultReader`]: reads the messages, one by one, into the columns of the result and its
//!   [`ResultBatch`]es, whose rows several workers can read at once.
//! - [`ResultColumn`]: a column of a result, with the type Accipiter gives it (CON-10.15).
//! - [`written`]: the values of a result in the form Accipiter gives them in `json` (CON-1.27).
//! - [`StreamRefusal`]: why the bytes are not a whole Arrow stream of a result.

mod batch;
mod cell;
mod column;
mod logical_type;
mod messages;
mod reader;
mod refusal;
#[cfg(feature = "streams-of-tests")]
pub mod streams_of_tests;
pub mod written;

pub use batch::ResultBatch;
pub use column::ResultColumn;
pub use messages::{MOST_MESSAGE_BYTES, StreamMessage, StreamMessages};
pub use reader::ResultReader;
pub use refusal::StreamRefusal;

#[cfg(test)]
mod tests;
