//! Arrow (8.5, number 8): the door of the Arrow library: reading results.
//!
//! A result travels as an Arrow stream (CON-10.2) and is read as it passes, never held whole
//! (PRF-3.1). This crate gives its form to the modules above it:
//!
//! - [`ResultColumn`]: a column of a result, with the type Accipiter gives it (CON-10.15).
//! - [`ResultReader`]: reads the bytes of one stream and gives its rows to a [`RowSink`].
//! - [`StreamRefusal`]: why the bytes are not a whole Arrow stream of a result.

mod column;
mod reader;
mod refusal;

pub use column::ResultColumn;
pub use reader::{ResultReader, RowSink};
pub use refusal::StreamRefusal;
