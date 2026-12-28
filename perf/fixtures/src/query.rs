//! The queries of the fixtures, in the wide-table form of Menura (Menura QRY-3, QRY-4), as the
//! member `query` of `accipiter.request` holds them.

use serde_json::{Map, Value, json};

/// The first and the last day of a range, both in it.
pub(crate) type Range = (&'static str, &'static str);

/// A query, written by [`Query::document`].
#[derive(Clone, Debug, Default)]
pub(crate) struct Query {
    /// The metrics, by their names.
    pub(crate) metrics: Vec<String>,
    /// The fields the rows are grouped by, by their references.
    pub(crate) dimensions: Vec<&'static str>,
    /// The field cut to a level of dates, and the level.
    pub(crate) grain: Option<(&'static str, &'static str)>,
    /// The field with a range of dates, and the range.
    pub(crate) range: Option<(&'static str, Range)>,
    /// The filter: a constant of the fixtures.
    pub(crate) filter: Option<String>,
    /// The outputs the rows are ordered by, each descending or not.
    pub(crate) order: Vec<(String, bool)>,
    /// The most rows.
    pub(crate) limit: Option<usize>,
}

impl Query {
    /// The query as Accipiter receives it.
    pub(crate) fn document(&self) -> Value {
        let mut members = Map::new();
        if !self.metrics.is_empty() {
            members.insert("metrics".to_owned(), json!(self.metrics));
        }
        if !self.dimensions.is_empty() {
            members.insert("dimensions".to_owned(), json!(self.dimensions));
        }
        if let Some(filter) = &self.filter {
            members.insert("filters".to_owned(), json!([filter]));
        }
        let extension = self.extension();
        if !extension.is_empty() {
            let mut data = extension;
            data.insert("namespace".to_owned(), json!("menura"));
            data.insert("version".to_owned(), json!(1));
            members.insert(
                "nonportable_extensions".to_owned(),
                json!([{"vendor_name": "MENURA", "data": data}]),
            );
        }
        Value::Object(members)
    }

    /// The members of Menura's extension the query uses.
    fn extension(&self) -> Map<String, Value> {
        let mut members = Map::new();
        if let Some((dimension, grain)) = self.grain {
            let grains = json!([{"dimension": dimension, "grain": grain}]);
            members.insert("time_grains".to_owned(), grains);
        }
        if let Some((dimension, (from, to))) = self.range {
            let range = json!({"dimension": dimension, "from": from, "to": to});
            members.insert("date_range".to_owned(), range);
        }
        if !self.order.is_empty() {
            let order: Vec<Value> = self
                .order
                .iter()
                .map(|(output, descending)| {
                    let direction = if *descending { "desc" } else { "asc" };
                    json!({"output": output, "direction": direction, "nulls": "last"})
                })
                .collect();
            members.insert("order_by".to_owned(), json!(order));
        }
        if let Some(limit) = self.limit {
            members.insert("limit".to_owned(), json!(limit));
        }
        members
    }
}

/// The canonical form of `query` (RFC 8785), by which a result is found. The names of a query are
/// ASCII, so the order of their bytes is the order of the canonical form, which is the one
/// `serde_json` keeps the members of an object in.
#[must_use]
pub fn canonical(query: &Value) -> String {
    query.to_string()
}
