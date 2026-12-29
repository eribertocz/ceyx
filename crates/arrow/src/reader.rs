//! Reading an Arrow stream as it passes.

use ceyx_contracts::document::AccipiterValue;

use crate::column::ResultColumn;
use crate::refusal::StreamRefusal;

/// What takes the rows of a stream, in their order.
pub trait RowSink: Send {
    /// Takes the columns of the stream, once and before any row.
    fn columns(&mut self, columns: &[ResultColumn]);

    /// Takes the next row: one value for each column, in the form Accipiter gives it in `json`
    /// (CON-1.27), so that a result is the same in both formats.
    fn row(&mut self, row: &[AccipiterValue]);
}

/// The reader of one Arrow stream. It holds at most the batch it reads, never the whole result
/// (PRF-3.1).
pub trait ResultReader: Send {
    /// Reads `bytes`, the next ones of the stream, cut anywhere, and gives `sink` every row they
    /// complete.
    ///
    /// # Errors
    ///
    /// [`StreamRefusal`] when the bytes are not those of a result; the reader reads no more.
    fn push(&mut self, bytes: &[u8], sink: &mut dyn RowSink) -> Result<(), StreamRefusal>;

    /// Ends the stream and gives the number of its rows.
    ///
    /// # Errors
    ///
    /// [`StreamRefusal::EndMissing`] when the end marker did not arrive (RCT-2.7).
    fn finish(self: Box<Self>) -> Result<u64, StreamRefusal>;
}
