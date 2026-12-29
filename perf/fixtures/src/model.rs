//! The invented model of the fixtures (TST-1.5): a company that sells products in stores, and
//! the points of a map. No name, member or value of it is of anyone.

use aws_lc_rs::digest::{SHA256, digest};
use serde_json::{Value, json};

use crate::cell::Cell;
use crate::column::{Column, LogicalType};
use crate::fingerprint::hexadecimal;

/// The identifier of the version of the model.
pub const VERSION: &str = "mh-4f2a";

/// How many metrics the reference table has: half of them amounts, half counts.
pub const METRICS: usize = 40;

/// The metric of the points of the map.
pub(crate) const POINT_METRIC: &str = "point_value";

/// A field of the model.
pub(crate) struct Field {
    /// Its reference: the dataset and the field.
    pub(crate) reference: &'static str,
    /// What a person reads.
    label: &'static str,
    /// Its logical type.
    pub(crate) logical_type: LogicalType,
    /// How many members it has when they are a short list of texts; zero when it has none.
    pub(crate) members: usize,
}

/// A field of `reference` whose members are `members` texts made from `label`.
const fn texts(reference: &'static str, label: &'static str, members: usize) -> Field {
    Field {
        reference,
        label,
        logical_type: LogicalType::Text,
        members,
    }
}

/// A field of `reference` without a list of members.
const fn plain(reference: &'static str, label: &'static str, logical_type: LogicalType) -> Field {
    Field {
        reference,
        label,
        logical_type,
        members: 0,
    }
}

/// The day of an order.
pub(crate) const ORDER_DATE: &str = "sales.order_date";

/// The number of an order, one for each row of the reference table.
pub(crate) const ORDER_NUMBER: &str = "sales.order_number";

/// The fields of the reference table, in its order (PRF-2.9).
pub(crate) const TABLE_FIELDS: [Field; 10] = [
    plain(ORDER_NUMBER, "Order", LogicalType::Integer),
    plain(ORDER_DATE, "Order date", LogicalType::Date),
    texts("sales.channel", "Channel", 5),
    texts("sales.campaign", "Campaign", 50),
    texts("stores.region", "Region", 8),
    texts("stores.city", "City", 40),
    texts("products.category", "Category", 10),
    texts("products.family", "Family", 10),
    texts("products.line", "Line", 10),
    texts("customers.segment", "Segment", 6),
];

/// The fields of the points of the map (PRF-2.11).
pub(crate) const POINT_FIELDS: [Field; 4] = [
    plain("points.latitude", "Latitude", LogicalType::Float),
    plain("points.longitude", "Longitude", LogicalType::Float),
    texts("points.kind", "Kind", 8),
    texts("points.district", "District", 20),
];

/// The field `reference` of the model.
pub(crate) fn field(reference: &str) -> Option<&'static Field> {
    TABLE_FIELDS
        .iter()
        .chain(&POINT_FIELDS)
        .find(|field| field.reference == reference)
}

impl Field {
    /// The name of the column that shows the field: its reference without the dataset.
    pub(crate) fn output(&self) -> &'static str {
        self.reference
            .split_once('.')
            .map_or(self.reference, |(_, name)| name)
    }

    /// The column that shows the field.
    pub(crate) fn column(&self) -> Column {
        Column::required(self.output(), self.logical_type)
    }

    /// The member at `place`, which goes around the list.
    pub(crate) fn member(&self, place: usize) -> Cell {
        Cell::Text(format!(
            "{} {:02}",
            self.label,
            place % self.members.max(1) + 1
        ))
    }

    /// Every member, in order.
    pub(crate) fn all_members(&self) -> Vec<Cell> {
        (0..self.members).map(|place| self.member(place)).collect()
    }
}

/// The members of the field `reference`, in the order Accipiter gives the values of a field;
/// none when the model has no such field or it has no list of members.
#[must_use]
pub fn members_of(reference: &str) -> Option<(Column, Vec<Cell>)> {
    let field = field(reference).filter(|field| field.members > 0)?;
    Some((field.column(), field.all_members()))
}

/// The name of the metric at `place` of the reference table.
pub(crate) fn metric_name(place: usize) -> String {
    if is_amount(place) {
        format!("amount_{:02}", place + 1)
    } else {
        format!("quantity_{:02}", place - METRICS / 2 + 1)
    }
}

/// Whether the metric at `place` is an amount, with two decimals, or a count.
pub(crate) const fn is_amount(place: usize) -> bool {
    place < METRICS / 2
}

/// The column that shows a metric.
pub(crate) fn metric_column(name: &str, amount: bool) -> Column {
    let logical_type = if amount {
        LogicalType::Decimal
    } else {
        LogicalType::Integer
    };
    Column::nullable(name, logical_type)
}

/// The catalog of a person who may see everything but `hidden`, the references and the names of
/// fields and metrics: an `accipiter.catalog` document whose version is that of its content.
#[must_use]
pub fn catalog(model: &str, hidden: &[String]) -> Value {
    let seen = |reference: &str| !hidden.iter().any(|name| name == reference);
    let datasets: Vec<Value> = ["sales", "stores", "products", "customers", "points"]
        .into_iter()
        .filter(|dataset| seen(dataset))
        .map(|dataset| dataset_entry(dataset, &seen))
        .collect();
    let metrics: Vec<Value> = (0..METRICS)
        .map(|place| (metric_name(place), is_amount(place), "sales"))
        .chain([(POINT_METRIC.to_owned(), true, "points")])
        .filter(|(name, _, dataset)| seen(name) && seen(dataset))
        .map(|(name, amount, dataset)| metric_entry(&name, amount, dataset))
        .collect();
    let content = json!({"model": model, "datasets": datasets, "metrics": metrics});
    let version = hexadecimal(digest(&SHA256, content.to_string().as_bytes()).as_ref());
    json!({
        "contract": "accipiter.catalog",
        "contract_version": "1.1.0",
        "catalog_version": format!("acc-cat1:{version}"),
        "model": model,
        "language": "und",
        "datasets": datasets,
        "metrics": metrics,
    })
}

/// The entry of `dataset` in the catalog, with its fields that are `seen`.
fn dataset_entry(dataset: &str, seen: &dyn Fn(&str) -> bool) -> Value {
    let fields: Vec<Value> = TABLE_FIELDS
        .iter()
        .chain(&POINT_FIELDS)
        .filter(|field| {
            seen(field.reference)
                && field
                    .reference
                    .split_once('.')
                    .is_some_and(|(owner, _)| owner == dataset)
        })
        .map(field_entry)
        .collect();
    json!({
        "reference": dataset,
        "label": capitalized(dataset),
        "description": format!("The invented {dataset} of the fixtures"),
        "fields": fields,
    })
}

/// The entry of `field` in the catalog.
fn field_entry(field: &Field) -> Value {
    let is_time = field.logical_type == LogicalType::Date;
    let grains: &[&str] = if is_time {
        &["day", "week", "month", "quarter", "year"]
    } else {
        &[]
    };
    json!({
        "reference": field.reference,
        "label": field.label,
        "description": format!("{} of the fixtures", field.label),
        "type": field.logical_type.in_catalog(),
        "personal": false,
        "is_time": is_time,
        "grains": grains,
    })
}

/// The entry of the metric `name` in the catalog, which reaches `dataset`.
fn metric_entry(name: &str, amount: bool, dataset: &str) -> Value {
    json!({
        "reference": name,
        "label": capitalized(&name.replace('_', " ")),
        "description": "An invented metric of the fixtures",
        "type": metric_column(name, amount).logical_type.in_catalog(),
        "personal": false,
        "kind": "base",
        "reachable_datasets": if dataset == "sales" {
            json!(["customers", "products", "sales", "stores"])
        } else {
            json!([dataset])
        },
    })
}

/// `text` with its first letter, an ASCII one, in upper case.
fn capitalized(text: &str) -> String {
    let mut characters = text.chars();
    characters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(characters).collect()
    })
}

/// The meaning of `columns`, as a receipt says it to the person (Accipiter RCP-2.6).
#[must_use]
pub fn meaning_of(columns: &[Column]) -> Value {
    let entries = columns.iter().map(|column| {
        let field = TABLE_FIELDS
            .iter()
            .chain(&POINT_FIELDS)
            .find(|field| field.output() == column.name);
        let entry = field.map_or_else(|| metric_entry(&column.name, true, "sales"), field_entry);
        json!({
            "name": column.name,
            "label": entry["label"],
            "description": entry["description"],
        })
    });
    entries.collect()
}
