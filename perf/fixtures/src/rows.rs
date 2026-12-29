//! The rows of a result, made when they are asked for, each by its place.

use crate::cell::Cell;
use crate::column::LogicalType;
use crate::seeded;

/// The rows of a result: how many, and each one by its place.
pub trait Rows: Send + Sync {
    /// How many rows there are.
    fn count(&self) -> usize;

    /// The row at `place`, a value for each column.
    fn row(&self, place: usize) -> Vec<Cell>;
}

/// Rows that are already written.
impl Rows for Vec<Vec<Cell>> {
    fn count(&self) -> usize {
        self.len()
    }

    fn row(&self, place: usize) -> Vec<Cell> {
        self.get(place).cloned().unwrap_or_default()
    }
}

/// One row for each combination of the members of some fields, as a grouped query answers: the
/// last field changes first. The values of the metrics are invented.
pub(crate) struct Combinations {
    /// The members of each field, in order.
    pub(crate) fields: Vec<Vec<Cell>>,
    /// The metrics.
    pub(crate) metrics: Vec<MetricValues>,
}

/// The invented values of a metric in one result.
#[derive(Clone, Copy)]
pub(crate) struct MetricValues {
    /// What makes the values of this metric in this result its own.
    pub(crate) stream: u64,
    /// Whether they are amounts, with two decimals, or counts.
    pub(crate) amount: bool,
}

/// One value in this many is null: a metric without a base row.
const ONE_NULL_IN: u64 = 97;

impl MetricValues {
    /// The value of the row at `place`.
    pub(crate) fn at(self, place: usize) -> Cell {
        let number = seeded::number([1, self.stream, place as u64]);
        if number.is_multiple_of(ONE_NULL_IN) {
            return Cell::Null;
        }
        // At most ten million, or a hundred thousand: neither passes 63 bits.
        let within = |most: u64| i64::try_from((number >> 8) % most).unwrap_or(0);
        if self.amount {
            Cell::Decimal(within(1_000_000_000))
        } else {
            Cell::Integer(within(100_000))
        }
    }
}

impl Rows for Combinations {
    fn count(&self) -> usize {
        self.fields.iter().map(Vec::len).product()
    }

    fn row(&self, place: usize) -> Vec<Cell> {
        let mut rest = place;
        let mut cells: Vec<Cell> = self
            .fields
            .iter()
            .rev()
            .map(|members| {
                let member = members.get(rest % members.len().max(1));
                rest /= members.len().max(1);
                member.cloned().unwrap_or(Cell::Null)
            })
            .collect();
        cells.reverse();
        cells.extend(self.metrics.iter().map(|metric| metric.at(place)));
        cells
    }
}

/// The rows of another result, whose first one has another last value.
pub(crate) struct ChangedFirstRow<'a> {
    /// The rows.
    pub(crate) rows: &'a dyn Rows,
    /// The type of the last column, for a value in the place of a null.
    pub(crate) last: LogicalType,
}

impl Rows for ChangedFirstRow<'_> {
    fn count(&self) -> usize {
        self.rows.count()
    }

    fn row(&self, place: usize) -> Vec<Cell> {
        let mut cells = self.rows.row(place);
        if let Some(cell) = cells.last_mut().filter(|_| place == 0) {
            *cell = match (&*cell, self.last) {
                (Cell::Text(text), _) => Cell::Text(format!("{text} changed")),
                (Cell::Integer(value), _) => Cell::Integer(value + 1),
                (Cell::Decimal(value), _) => Cell::Decimal(value + 1),
                (Cell::Float(value), _) => Cell::Float(value + 1.0),
                (Cell::Date(value), _) => Cell::Date(value + 1),
                (Cell::Null, LogicalType::Text) => Cell::Text("changed".to_owned()),
                (Cell::Null, LogicalType::Integer) => Cell::Integer(1),
                (Cell::Null, LogicalType::Decimal) => Cell::Decimal(1),
                (Cell::Null, LogicalType::Float) => Cell::Float(1.0),
                (Cell::Null, LogicalType::Date) => Cell::Date(1),
            };
        }
        cells
    }
}
