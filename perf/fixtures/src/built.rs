//! A result built beforehand: everything of its answer but what each request makes its own.

use std::fmt;

use arrow::error::ArrowError;
use serde_json::Value;

use crate::arrow_stream::arrow_stream;
use crate::column::Column;
use crate::fingerprint::{FingerprintFailure, fingerprint};
use crate::rows::Rows;

/// The most rows Accipiter answers as JSON (Accipiter REC-2.8).
const MOST_ROWS_IN_JSON: usize = 10_000;

/// A result that could not be built.
#[derive(Debug)]
pub enum BuildFailure {
    /// The Arrow library refused.
    Arrow(ArrowError),
    /// The fingerprint could not be computed.
    Fingerprint(FingerprintFailure),
    /// A value had to be changed in a result that has none.
    NothingToChange,
}

impl fmt::Display for BuildFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Arrow(error) => {
                write!(formatter, "the Arrow stream could not be written: {error}")
            }
            Self::Fingerprint(error) => error.fmt(formatter),
            Self::NothingToChange => formatter.write_str("the result has no value to change"),
        }
    }
}

impl std::error::Error for BuildFailure {}

/// A result ready to be sent.
#[derive(Clone, Debug)]
pub struct Built {
    /// Its columns, as `accipiter.result` writes them.
    pub columns: String,
    /// How many rows it has.
    pub rows: usize,
    /// Its rows, as `accipiter.result` writes them; none when they are too many for JSON.
    pub json_rows: Option<String>,
    /// Its Arrow stream, the end mark included.
    pub arrow: Vec<u8>,
    /// Its fingerprint, which the receipt signs.
    pub fingerprint: String,
}

impl Built {
    /// Builds the result with `columns` and `rows`.
    ///
    /// # Errors
    ///
    /// [`BuildFailure`] when a library refuses.
    pub fn of(columns: &[Column], rows: &dyn Rows) -> Result<Self, BuildFailure> {
        let fingerprint = fingerprint(columns, rows).map_err(BuildFailure::Fingerprint)?;
        Ok(Self {
            fingerprint,
            ..Self::without_fingerprint(columns, rows)?
        })
    }

    /// Builds the bytes of the result, without its fingerprint, which takes most of the time.
    ///
    /// # Errors
    ///
    /// [`BuildFailure`] when the Arrow library refuses.
    pub fn without_fingerprint(columns: &[Column], rows: &dyn Rows) -> Result<Self, BuildFailure> {
        let documents: Vec<Value> = columns.iter().map(Column::document).collect();
        Ok(Self {
            columns: Value::Array(documents).to_string(),
            rows: rows.count(),
            json_rows: (rows.count() <= MOST_ROWS_IN_JSON).then(|| json_rows(rows)),
            arrow: arrow_stream(columns, rows).map_err(BuildFailure::Arrow)?,
            fingerprint: String::new(),
        })
    }
}

/// `rows` as `accipiter.result` writes them.
fn json_rows(rows: &dyn Rows) -> String {
    let mut text = String::from("[");
    for place in 0..rows.count() {
        text.push_str(if place == 0 { "[" } else { ",[" });
        for (position, cell) in rows.row(place).iter().enumerate() {
            if position > 0 {
                text.push(',');
            }
            cell.write_json(&mut text);
        }
        text.push(']');
    }
    text.push(']');
    text
}
