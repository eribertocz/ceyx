//! The reading of a stream: what the library writes is read back in the form of Accipiter, and
//! nothing else is taken for a result.

mod streams;
mod types;

use std::sync::Arc;

use arrow::array::{ArrayRef, RecordBatch};
use arrow::datatypes::{Field, Schema};
use arrow::ipc::writer::StreamWriter;
use ceyx_contracts::document::AccipiterValue;

use crate::{ResultColumn, ResultReader, StreamMessages, StreamRefusal};

/// The length of the end marker.
const END_BYTES: usize = 8;

/// The stream of `batches`, whose columns are `fields`, with its end marker.
fn stream_of(fields: Vec<Field>, batches: Vec<Vec<ArrayRef>>) -> Vec<u8> {
    let schema = Arc::new(Schema::new(fields));
    let mut writer = StreamWriter::try_new(Vec::new(), &schema).unwrap();
    for arrays in batches {
        let batch = RecordBatch::try_new(Arc::clone(&schema), arrays).unwrap();
        writer.write(&batch).unwrap();
    }
    writer.finish().unwrap();
    writer.into_inner().unwrap()
}

/// What a stream holds: its columns and its rows.
type Whole = (Vec<ResultColumn>, Vec<Vec<AccipiterValue>>);

/// The columns and the rows of `stream`, read in pieces of `piece` bytes.
fn read_in_pieces(stream: &[u8], piece: usize) -> Result<Whole, StreamRefusal> {
    let mut messages = StreamMessages::default();
    let mut reader = ResultReader::default();
    let mut rows = Vec::new();
    for mut bytes in stream.chunks(piece) {
        while let Some(message) = messages.next(&mut bytes)? {
            if let Some(batch) = reader.read(message)? {
                for place in 0..batch.rows() {
                    rows.push(batch.row(place)?);
                }
            }
        }
    }
    if !messages.is_ended() {
        return Err(StreamRefusal::EndMissing);
    }
    let columns = reader.columns().ok_or(StreamRefusal::NotArrow)?;
    Ok((columns.to_vec(), rows))
}
