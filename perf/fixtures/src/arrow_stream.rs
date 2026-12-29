//! A result as an Arrow IPC stream, with the Arrow type the executor contract of Menura gives to
//! each logical type (Menura EXE-3).

use std::sync::Arc;

use arrow::array::{
    ArrayRef, Date32Array, Decimal128Array, Float64Array, Int64Array, RecordBatch, StringArray,
};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::error::ArrowError;
use arrow::ipc::writer::StreamWriter;

use crate::cell::Cell;
use crate::column::{Column, DECIMAL_PRECISION, DECIMAL_SCALE, LogicalType};
use crate::rows::Rows;

/// The rows of one batch of a stream.
const BATCH_ROWS: usize = 8_192;

/// The stream of the result with `columns` and `rows`, its end mark included.
///
/// # Errors
///
/// The error of the library when it refuses the arrays.
pub(crate) fn arrow_stream(columns: &[Column], rows: &dyn Rows) -> Result<Vec<u8>, ArrowError> {
    let fields: Vec<Field> = columns
        .iter()
        .map(|column| {
            Field::new(
                &column.name,
                data_type(column.logical_type),
                column.nullable,
            )
        })
        .collect();
    let schema = Arc::new(Schema::new(fields));
    let mut writer = StreamWriter::try_new(Vec::new(), &schema)?;
    for first in (0..rows.count()).step_by(BATCH_ROWS) {
        let last = (first + BATCH_ROWS).min(rows.count());
        let mut cells: Vec<Vec<Cell>> = vec![Vec::with_capacity(last - first); columns.len()];
        for place in first..last {
            for (column, cell) in cells.iter_mut().zip(rows.row(place)) {
                column.push(cell);
            }
        }
        let arrays = columns
            .iter()
            .zip(&cells)
            .map(|(column, cells)| array(column.logical_type, cells))
            .collect::<Result<Vec<ArrayRef>, ArrowError>>()?;
        writer.write(&RecordBatch::try_new(Arc::clone(&schema), arrays)?)?;
    }
    writer.finish()?;
    writer.into_inner()
}

/// The Arrow type of `logical_type`.
fn data_type(logical_type: LogicalType) -> DataType {
    match logical_type {
        LogicalType::Text => DataType::Utf8,
        LogicalType::Integer => DataType::Int64,
        LogicalType::Decimal => {
            DataType::Decimal128(DECIMAL_PRECISION, DECIMAL_SCALE.cast_signed())
        }
        LogicalType::Float => DataType::Float64,
        LogicalType::Date => DataType::Date32,
    }
}

/// The array of `cells`, which are of `logical_type` or null.
fn array(logical_type: LogicalType, cells: &[Cell]) -> Result<ArrayRef, ArrowError> {
    /// The value of each cell that is of the kind `$kind`, with `$value` as the array holds it.
    macro_rules! values {
        ($array:ty, $kind:ident($value:ident) => $held:expr) => {
            cells
                .iter()
                .map(|cell| match cell {
                    Cell::$kind($value) => Some($held),
                    _ => None,
                })
                .collect::<$array>()
        };
    }
    Ok(match logical_type {
        LogicalType::Text => Arc::new(values!(StringArray, Text(text) => text.as_str())),
        LogicalType::Integer => Arc::new(values!(Int64Array, Integer(value) => *value)),
        LogicalType::Decimal => Arc::new(
            values!(Decimal128Array, Decimal(hundredths) => i128::from(*hundredths))
                .with_precision_and_scale(DECIMAL_PRECISION, DECIMAL_SCALE.cast_signed())?,
        ),
        LogicalType::Float => Arc::new(values!(Float64Array, Float(value) => *value)),
        LogicalType::Date => Arc::new(values!(Date32Array, Date(days) => *days)),
    })
}
