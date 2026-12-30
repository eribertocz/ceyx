//! A batch of the rows of a result.

use std::fmt;

use arrow::array::RecordBatch;
use ceyx_contracts::document::AccipiterValue;

use crate::cell::value_at;
use crate::refusal::StreamRefusal;

/// Some rows of a result, one after another. A clone shares them, so several workers read the rows
/// of one batch at once. Its `Debug` shows no value (ENG-3.10).
#[derive(Clone)]
pub struct ResultBatch(RecordBatch);

impl ResultBatch {
    /// The rows of `batch`.
    pub(crate) const fn new(batch: RecordBatch) -> Self {
        Self(batch)
    }

    /// How many rows it has.
    #[must_use]
    pub fn rows(&self) -> usize {
        self.0.num_rows()
    }

    /// The row at `place`: one value for each column, in the form Accipiter gives it in `json`
    /// (CON-1.27), so that a result is the same in both formats.
    ///
    /// # Errors
    ///
    /// [`StreamRefusal::NotArrow`] when there is no such row, or a value of it is out of the bounds
    /// of its type.
    pub fn row(&self, place: usize) -> Result<Vec<AccipiterValue>, StreamRefusal> {
        if place >= self.rows() {
            return Err(StreamRefusal::NotArrow);
        }
        self.0
            .columns()
            .iter()
            .map(|array| value_at(array.as_ref(), place))
            .collect::<Option<_>>()
            .ok_or(StreamRefusal::NotArrow)
    }
}

impl fmt::Debug for ResultBatch {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ResultBatch")
            .field("rows", &self.rows())
            .finish_non_exhaustive()
    }
}
