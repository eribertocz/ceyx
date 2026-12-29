//! The reference table, pivot and map at their full size (PRF-2.9 to PRF-2.11), whose rows are
//! made as they are read.

use std::sync::Arc;

use crate::cell::Cell;
use crate::column::Column;
use crate::dates;
use crate::model::{self, Field, METRICS, ORDER_DATE, ORDER_NUMBER, POINT_FIELDS, TABLE_FIELDS};
use crate::query::Query;
use crate::question::Question;
use crate::rows::{MetricValues, Rows};
use crate::seeded;

/// The rows of the reference table.
pub(crate) const TABLE_ROWS: usize = 2_000_000;

/// The rows of a page of the table, each asked by the last order of the page before.
pub(crate) const PAGE_ROWS: usize = 2_000;

/// The fields of the rows of the pivot: 10 members each, 1 000 rows in all.
const PIVOT_ROWS: [&str; 3] = ["products.category", "products.family", "products.line"];

/// The field of its columns, of 50 members.
const PIVOT_COLUMN: &str = "sales.campaign";

/// The points of the map.
pub(crate) const POINTS: usize = 1_000_000;

/// The streams of the invented values of each large fixture.
const TABLE_STREAM: u64 = 1_000;
/// The stream of the pivot.
const PIVOT_STREAM: u64 = 2_000;
/// The stream of the map.
const MAP_STREAM: u64 = 3_000;

/// The rows of the reference table from `first`, `count` of them.
struct TableRows {
    /// The place of the first row.
    first: usize,
    /// How many.
    count: usize,
}

impl Rows for TableRows {
    fn count(&self) -> usize {
        self.count
    }

    fn row(&self, place: usize) -> Vec<Cell> {
        let place = self.first + place;
        let fields = (0..).zip(&TABLE_FIELDS).map(|(position, field)| {
            let number = seeded::number([TABLE_STREAM, position, place as u64]);
            table_cell(field, place, number)
        });
        let metrics = (0..METRICS).zip(TABLE_STREAM..).map(|(metric, stream)| {
            let amount = model::is_amount(metric);
            MetricValues { stream, amount }.at(place)
        });
        fields.chain(metrics).collect()
    }
}

/// The value of `field` in the row at `place` of the table, chosen by `number`.
fn table_cell(field: &Field, place: usize, number: u64) -> Cell {
    // Less than 1 096, the days of the three years 2024 to 2026.
    let within = |most: u64| i32::try_from(number % most).unwrap_or(0);
    match field.reference {
        ORDER_NUMBER => Cell::Integer(order_number(place)),
        ORDER_DATE => Cell::Date(dates::days_since_epoch(2024, 1, 1) + within(1_096)),
        _ => field.member(usize::try_from(number % 1_000_000).unwrap_or(0)),
    }
}

/// The number of the order in the row at `place`: the first is 1.
fn order_number(place: usize) -> i64 {
    i64::try_from(place).unwrap_or(i64::MAX - 1) + 1
}

/// The pages of the reference table, in order: each a question of its own.
pub(crate) fn table() -> Vec<Question> {
    let columns: Vec<Column> = TABLE_FIELDS
        .iter()
        .map(Field::column)
        .chain((0..METRICS).map(|metric| {
            model::metric_column(&model::metric_name(metric), model::is_amount(metric))
        }))
        .collect();
    (0..TABLE_ROWS)
        .step_by(PAGE_ROWS)
        .enumerate()
        .map(|(page, first)| {
            let after =
                (first > 0).then(|| format!("{ORDER_NUMBER} > {}", order_number(first - 1)));
            let query = Query {
                metrics: (0..METRICS).map(model::metric_name).collect(),
                dimensions: TABLE_FIELDS.iter().map(|field| field.reference).collect(),
                filter: after,
                // A limit needs every field in the order (Menura QRY-4.6).
                order: TABLE_FIELDS
                    .iter()
                    .map(|field| (field.output().to_owned(), false))
                    .collect(),
                limit: Some(PAGE_ROWS),
                ..Query::default()
            };
            let count = PAGE_ROWS.min(TABLE_ROWS - first);
            let rows = TableRows { first, count };
            let name = format!("reference_table/page_{:04}", page + 1);
            Question::new(name, &query, columns.clone(), Arc::new(rows))
        })
        .collect()
}

/// The question of the reference pivot: 1 000 rows by 50 columns by 2 metrics, 100 000 cells.
pub(crate) fn pivot() -> Question {
    let fields: Vec<&Field> = PIVOT_ROWS
        .iter()
        .chain([&PIVOT_COLUMN])
        .filter_map(|reference| model::field(reference))
        .collect();
    let metrics = [0, METRICS / 2];
    let query = Query {
        metrics: metrics.map(model::metric_name).to_vec(),
        dimensions: fields.iter().map(|field| field.reference).collect(),
        order: fields
            .iter()
            .map(|field| (field.output().to_owned(), false))
            .collect(),
        ..Query::default()
    };
    let columns = fields
        .iter()
        .map(|field| field.column())
        .chain(metrics.map(|metric| {
            model::metric_column(&model::metric_name(metric), model::is_amount(metric))
        }))
        .collect();
    let rows = crate::rows::Combinations {
        fields: fields.iter().map(|field| field.all_members()).collect(),
        metrics: metrics
            .into_iter()
            .zip(PIVOT_STREAM..)
            .map(|(metric, stream)| MetricValues {
                stream,
                amount: model::is_amount(metric),
            })
            .collect(),
    };
    Question::new(
        "reference_pivot/cells".to_owned(),
        &query,
        columns,
        Arc::new(rows),
    )
}

/// Which points a question of the map leaves: how many of each group of `out_of`, from the
/// first, and how many points follow one another in the same place of the group.
#[derive(Clone, Copy)]
struct Filtered {
    /// How many points in a row share a place of the group.
    together: usize,
    /// How many places of the group are kept.
    kept: usize,
    /// How many places the group has.
    out_of: usize,
}

/// The points of the map that a filter leaves.
struct Points(Filtered);

impl Points {
    /// The place, among all the points, of the point at `place` among those left.
    fn among_all(&self, place: usize) -> usize {
        let Filtered {
            together,
            kept,
            out_of,
        } = self.0;
        let left_in_group = together * kept;
        place / left_in_group * together * out_of + place % left_in_group
    }
}

impl Rows for Points {
    fn count(&self) -> usize {
        POINTS / self.0.out_of * self.0.kept
    }

    fn row(&self, place: usize) -> Vec<Cell> {
        let place = self.among_all(place);
        // Four decimals, about ten meters, over a square of ten degrees.
        let coordinate = |stream: u64, least: i32| {
            let number = seeded::number([MAP_STREAM, stream, place as u64]) % 100_000;
            Cell::Float(f64::from(least + i32::try_from(number).unwrap_or(0)) / 10_000.0)
        };
        let value = MetricValues {
            stream: MAP_STREAM,
            amount: true,
        };
        vec![
            coordinate(0, 350_000),
            coordinate(1, -80_000),
            POINT_FIELDS[2].member(place),
            value.at(place),
        ]
    }
}

/// The questions of the reference map: every point, and the two filters that leave exactly
/// 250 000 and 50 000 of them. A point has the kind of its place, 8 in turn, and 8 points in a
/// row are of one district, 20 in turn.
pub(crate) fn map() -> Vec<Question> {
    let every = Filtered {
        together: 1,
        kept: 1,
        out_of: 1,
    };
    let two_kinds = Filtered {
        kept: 2,
        out_of: 8,
        ..every
    };
    let one_district = Filtered {
        together: 8,
        kept: 1,
        out_of: 20,
    };
    let shown = &POINT_FIELDS[..3];
    [
        ("every_point", None, every),
        (
            "250_000_points",
            Some("points.kind IN ('Kind 01', 'Kind 02')"),
            two_kinds,
        ),
        (
            "50_000_points",
            Some("points.district = 'District 01'"),
            one_district,
        ),
    ]
    .into_iter()
    .map(|(name, filter, kept)| {
        let query = Query {
            metrics: vec![model::POINT_METRIC.to_owned()],
            dimensions: shown.iter().map(|field| field.reference).collect(),
            filter: filter.map(str::to_owned),
            ..Query::default()
        };
        let columns = shown
            .iter()
            .map(Field::column)
            .chain([model::metric_column(model::POINT_METRIC, true)])
            .collect();
        let name = format!("reference_map/{name}");
        Question::new(name, &query, columns, Arc::new(Points(kept)))
    })
    .collect()
}
