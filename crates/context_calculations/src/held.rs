//! A result held whole.

use std::fmt;

use ceyx_arrow::ResultColumn;
use ceyx_contracts::document::AccipiterValue;

use crate::calculate::CalculationRefusal;

/// The most rows of a result Ceyx calculates on (PRF-3.4).
pub const MOST_ROWS: usize = 10_000;

/// A result held whole, of at most [`MOST_ROWS`] rows. Its `Debug` shows no value (ENG-3.10).
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct HeldResult<'a> {
    /// Its columns.
    columns: &'a [ResultColumn],
    /// Its rows.
    rows: &'a [Vec<AccipiterValue>],
}

impl<'a> HeldResult<'a> {
    /// The result of `columns` and `rows`, or `None` when it is over the bound: its values are then
    /// delivered without calculated columns (CON-10.10).
    #[must_use]
    pub fn new(columns: &'a [ResultColumn], rows: &'a [Vec<AccipiterValue>]) -> Option<Self> {
        (rows.len() <= MOST_ROWS).then_some(Self { columns, rows })
    }

    /// Its columns.
    #[must_use]
    pub const fn columns(&self) -> &'a [ResultColumn] {
        self.columns
    }

    /// Its rows, one value for each column.
    #[must_use]
    pub const fn rows(&self) -> &'a [Vec<AccipiterValue>] {
        self.rows
    }

    /// The position of the column `name`.
    pub(crate) fn place_of(&self, name: &str) -> Result<usize, CalculationRefusal> {
        self.columns
            .iter()
            .position(|column| column.name == name)
            .ok_or(CalculationRefusal::ColumnMissing)
    }

    /// The positions of the columns `names`.
    pub(crate) fn places_of(&self, names: &[String]) -> Result<Vec<usize>, CalculationRefusal> {
        names.iter().map(|name| self.place_of(name)).collect()
    }
}

impl fmt::Debug for HeldResult<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("HeldResult")
            .field("rows", &self.rows.len())
            .finish_non_exhaustive()
    }
}
