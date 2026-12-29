//! Reading the messages of one stream into the columns and the rows of a result.

use arrow::buffer::Buffer;
use arrow::ipc::reader::StreamDecoder;

use crate::batch::ResultBatch;
use crate::column::ResultColumn;
use crate::logical_type::column_of;
use crate::messages::StreamMessage;
use crate::refusal::StreamRefusal;

/// The reader of the messages of one stream, in their order. It holds no message: a batch lives as
/// long as who asked for it keeps it (PRF-3.1).
#[derive(Default)]
pub struct ResultReader {
    /// The decoder of the library.
    decoder: StreamDecoder,
    /// The columns, once the first message was read.
    columns: Option<Vec<ResultColumn>>,
}

impl ResultReader {
    /// The columns of the result, once the first message of the stream was read (CON-10.16). An
    /// Arrow stream does not say whether an integer of 128 bits has a sign (Menura EXE-3.1): its
    /// column says that it has.
    #[must_use]
    pub fn columns(&self) -> Option<&[ResultColumn]> {
        self.columns.as_deref()
    }

    /// Reads `message`, the next one of the stream: the columns, or a batch of rows.
    ///
    /// # Errors
    ///
    /// [`StreamRefusal`] when it is not a message of a result; the stream is read no more.
    pub fn read(&mut self, message: StreamMessage) -> Result<Option<ResultBatch>, StreamRefusal> {
        let mut buffer = Buffer::from_vec(message.0);
        let batch = self
            .decoder
            .decode(&mut buffer)
            .map_err(|_| StreamRefusal::NotArrow)?;
        if self.columns.is_none() {
            let schema = self.decoder.schema().ok_or(StreamRefusal::NotArrow)?;
            // Without a column, a message of a few bytes could say that it has any number of rows.
            if schema.fields().is_empty() {
                return Err(StreamRefusal::ColumnType);
            }
            let columns = schema.fields().iter().map(|field| column_of(field));
            self.columns = Some(columns.collect::<Result<_, _>>()?);
        }
        Ok(batch.map(ResultBatch::new))
    }
}
