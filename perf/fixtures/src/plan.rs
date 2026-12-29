//! What each kind of panel of a dashboard asks for: a question for each row of KPI-1.25 or of
//! CHT-4.7 its definition uses.

use std::cmp::Ordering;
use std::sync::Arc;

use crate::cell::Cell;
use crate::column::Column;
use crate::dates;
use crate::model::{self, ORDER_DATE};
use crate::query::{Query, Range};
use crate::question::Question;
use crate::rows::{Combinations, MetricValues, Rows};

/// The range of every panel: the first half of 2026.
pub(crate) const HALF_YEAR: Range = ("2026-01-01", "2026-06-30");

/// The same half of the year before, for the comparisons.
const HALF_YEAR_BEFORE: Range = ("2025-01-01", "2025-06-30");

/// The range of the trend of a card: the 12 months that end with the half year.
const TREND: Range = ("2025-07-01", "2026-06-30");

/// How many bars a chart shows when its author does not say (CHT-4.2).
const BARS: usize = 12;

/// A kind of panel, with what decides how many questions it needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A card with its value, the comparison with the year before and its trend: 3 questions.
    Kpi,
    /// A line by month with its comparison: 2 questions.
    Line,
    /// Bars by the members of a field: 1 question; one more each with the whole they divide and
    /// with a comparison.
    Bar {
        /// The field.
        field: &'static str,
        /// Whether each bar is a part of a whole.
        parts_of_whole: bool,
        /// Whether it is compared with the year before.
        compared: bool,
    },
    /// The parts of a whole, one for each member of a field: 2 questions.
    Pie {
        /// The field.
        field: &'static str,
    },
    /// A table of two fields and two metrics: 1 question.
    Table {
        /// The fields.
        fields: [&'static str; 2],
    },
}

/// The queries of one metric.
struct OfMetric(String);

impl OfMetric {
    /// The metric by `dimensions` in `range`.
    fn by(&self, dimensions: &[&'static str], range: Range) -> Query {
        Query {
            metrics: vec![self.0.clone()],
            dimensions: dimensions.to_vec(),
            range: Some((ORDER_DATE, range)),
            ..Query::default()
        }
    }

    /// The metric in all of `range`.
    fn whole(&self, range: Range) -> Query {
        self.by(&[], range)
    }

    /// The metric in each month of `range`.
    fn by_month(&self, range: Range) -> Query {
        Query {
            grain: Some((ORDER_DATE, "month")),
            order: vec![("order_date".to_owned(), false)],
            ..self.by(&[ORDER_DATE], range)
        }
    }

    /// The metric by the members of `field`, the largest first, at most `limit` of them.
    fn largest_first(&self, field: &'static str, range: Range, limit: Option<usize>) -> Query {
        let output = model::field(field).map_or(field, |field| field.output());
        Query {
            order: vec![(self.0.clone(), true), (output.to_owned(), false)],
            limit,
            ..self.by(&[field], range)
        }
    }
}

/// The questions of the panel `panel` of `kind`, whose metric is at `metric`.
pub(crate) fn questions(panel: &str, kind: Kind, metric: usize) -> Vec<Question> {
    let of_metric = OfMetric(model::metric_name(metric));
    let asked = match kind {
        Kind::Kpi => vec![
            ("value", of_metric.whole(HALF_YEAR)),
            ("comparison", of_metric.whole(HALF_YEAR_BEFORE)),
            ("trend", of_metric.by_month(TREND)),
        ],
        Kind::Line => vec![
            ("marks", of_metric.by_month(HALF_YEAR)),
            ("comparison", of_metric.by_month(HALF_YEAR_BEFORE)),
        ],
        Kind::Bar {
            field,
            parts_of_whole,
            compared,
        } => {
            let bars = |range| of_metric.largest_first(field, range, Some(BARS));
            let marks = Some(("marks", bars(HALF_YEAR)));
            let whole = parts_of_whole.then(|| ("whole", of_metric.whole(HALF_YEAR)));
            let comparison = compared.then(|| ("comparison", bars(HALF_YEAR_BEFORE)));
            [marks, whole, comparison].into_iter().flatten().collect()
        }
        Kind::Pie { field } => vec![
            ("marks", of_metric.largest_first(field, HALF_YEAR, None)),
            ("whole", of_metric.whole(HALF_YEAR)),
        ],
        Kind::Table { fields } => {
            let mut query = of_metric.by(&fields, HALF_YEAR);
            query.metrics.push(model::metric_name(metric + 1));
            vec![("rows", query)]
        }
    };
    asked
        .into_iter()
        .map(|(need, query)| question(format!("{panel}/{need}"), &query))
        .collect()
}

/// The question `name` that asks `query`, with the result its grouping gives: a row for each
/// combination of the members of its fields, in the order it asks for.
fn question(name: String, query: &Query) -> Question {
    let fields: Vec<_> = query
        .dimensions
        .iter()
        .filter_map(|reference| model::field(reference))
        .collect();
    let members = fields.iter().map(|field| {
        let months = query.range.filter(|_| field.reference == ORDER_DATE);
        months.map_or_else(|| field.all_members(), |(_, range)| months_of(range))
    });
    let stream = stream_of(query);
    let amounts = query.metrics.iter().map(|name| name.starts_with("amount"));
    let combinations = Combinations {
        fields: members.collect(),
        metrics: (stream..)
            .zip(amounts.clone())
            .map(|(stream, amount)| MetricValues { stream, amount })
            .collect(),
    };
    let columns: Vec<Column> = fields
        .iter()
        .map(|field| field.column())
        .chain(
            query
                .metrics
                .iter()
                .zip(amounts)
                .map(|(name, amount)| model::metric_column(name, amount)),
        )
        .collect();
    let mut rows: Vec<Vec<Cell>> = (0..combinations.count())
        .map(|place| combinations.row(place))
        .collect();
    if query
        .order
        .first()
        .is_some_and(|(_, descending)| *descending)
    {
        rows.sort_by(largest_metric_first);
    }
    rows.truncate(query.limit.unwrap_or(usize::MAX));
    Question::new(name, query, columns, Arc::new(rows))
}

/// The order of two rows by their last value, the largest first and no value at the end; the
/// rows are in the order of their fields already, and the sort keeps it.
fn largest_metric_first(one: &Vec<Cell>, other: &Vec<Cell>) -> Ordering {
    let size = |row: &Vec<Cell>| match row.last() {
        Some(Cell::Decimal(value) | Cell::Integer(value)) => Some(*value),
        _ => None,
    };
    size(other).cmp(&size(one))
}

/// The first day of each month of `range`.
fn months_of((from, to): Range) -> Vec<Cell> {
    let part = |date: &str, place: usize| -> i32 {
        date.split('-')
            .nth(place)
            .and_then(|text| text.parse().ok())
            .unwrap_or(0)
    };
    let month_of = |date: &str| part(date, 0) * 12 + part(date, 1) - 1;
    (month_of(from)..=month_of(to))
        .map(|month| Cell::Date(dates::days_since_epoch(month / 12, month % 12 + 1, 1)))
        .collect()
}

/// What makes the values of the result of `query` its own: the FNV-1a hash of its canonical form,
/// so that the same query has the same result in every dashboard.
fn stream_of(query: &Query) -> u64 {
    crate::query::canonical(&query.document())
        .bytes()
        .fold(0xCBF2_9CE4_8422_2325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01B3)
        })
        // Room for the metrics of the query, each with the stream after the one before.
        >> 8
}
