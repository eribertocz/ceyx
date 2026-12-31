//! A query of Menura in its wide-table form (Menura QRY-3, QRY-4), inside the request of Accipiter.

use ceyx_accipiter_client::{QueryRequest, ResultFormat};
use ceyx_contracts::document::{JsonPointer, Node, SafeInteger};
use ceyx_contracts::error::Failure;
use ceyx_dates::{CalendarUnit, GregorianCalendar};

use crate::clause::{Clause, Days, Test};
use crate::model::Item;
use crate::names::output_of;
use crate::nodes::{object, written};

/// The contract of a request, and its version.
const CONTRACT: (&str, &str) = ("accipiter.request", "1.0.0");

/// Where the extension of Menura is in a request.
const EXTENSION: &str = "/query/nonportable_extensions/0/data";

/// The first number of rows that travels as a stream (PRF-3.15).
const ROWS_OF_A_STREAM: usize = 2_000;

/// The cells of the largest answer in `json`: at 128 bytes each, the 256 KiB of PRF-3.15.
const MOST_CELLS: usize = 2_048;

/// A metric or a field a query selects.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Selected<'a> {
    /// The item.
    pub(crate) item: Item<'a>,
    /// The level its dates are cut to.
    pub(crate) grain: Option<CalendarUnit>,
    /// The place of the panel it answers.
    pub(crate) place: &'a str,
    /// Its position in the place.
    pub(crate) position: usize,
    /// The place of the definition it came from.
    pub(crate) origin: JsonPointer,
}

/// The path between two datasets the author chose (CON-3.9).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ChosenPath<'a> {
    /// The dataset it starts from.
    pub(crate) from: &'a str,
    /// The dataset it arrives at.
    pub(crate) to: &'a str,
    /// Its name.
    pub(crate) path: &'a str,
}

/// A query.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct WideQuery<'a> {
    /// Its fields.
    pub(crate) fields: Vec<Selected<'a>>,
    /// Its metrics.
    pub(crate) metrics: Vec<Selected<'a>>,
    /// Its conditions.
    pub(crate) clauses: Vec<Clause<'a>>,
    /// The one of its conditions that is its range of dates.
    pub(crate) range: Option<usize>,
    /// The paths its author chose.
    pub(crate) paths: Vec<ChosenPath<'a>>,
    /// The positions of the outputs it is ordered by, each the largest first or not.
    pub(crate) order: Vec<(usize, bool)>,
    /// The most rows.
    pub(crate) limit: Option<usize>,
}

/// A request with the places of the definition its parts came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Traced<T> {
    /// What is asked.
    pub(crate) request: T,
    /// Each place of the request and the one of the definition it came from.
    pub(crate) origins: Vec<(String, JsonPointer)>,
}

/// The position of the condition that is the range of dates of a query (Menura QRY-4.2): the first
/// one on `field`, that of the axis, or else the first one there is (CHT-4.8).
pub(crate) fn range_among(clauses: &[Clause<'_>], field: Option<Item<'_>>) -> Option<usize> {
    let is_range = |clause: &Clause<'_>| matches!(&clause.test, Test::Days(days) if days.from.is_some() && days.to.is_some());
    let on_field = |clause: &Clause<'_>| Some(clause.field) == field;
    clauses
        .iter()
        .position(|clause| is_range(clause) && on_field(clause))
        .or_else(|| clauses.iter().position(is_range))
}

impl<'a> WideQuery<'a> {
    /// Its outputs, the fields before the metrics.
    pub(crate) fn outputs(&self) -> impl Iterator<Item = &Selected<'a>> {
        self.fields.iter().chain(&self.metrics)
    }

    /// The name of each of its outputs. Two that would have one name, in any case, each have a name
    /// of their own: Menura could not tell which of them an order names (Menura QRY-8.2).
    pub(crate) fn output_names(&self) -> Vec<String> {
        let own: Vec<String> = self
            .outputs()
            .map(|output| output_of(output.item.reference()))
            .collect();
        let is_shared = |name: &String| {
            let same = |other: &&String| other.to_uppercase() == name.to_uppercase();
            own.iter().filter(same).count() > 1
        };
        own.iter()
            .enumerate()
            .map(|(position, name)| {
                if is_shared(name) {
                    format!("ceyx_column_{}", position + 1)
                } else {
                    name.clone()
                }
            })
            .collect()
    }

    /// The days of its range of dates.
    pub(crate) fn days(&self) -> Option<&Days> {
        match &self.clauses.get(self.range?)?.test {
            Test::Days(days) => Some(days),
            Test::Values(..) => None,
        }
    }

    /// This query with the days `days` in its range.
    pub(crate) fn in_days(&self, days: Days) -> Self {
        let mut query = self.clone();
        let range = query.range.and_then(|range| query.clauses.get_mut(range));
        if let Some(clause) = range {
            clause.test = Test::Days(days);
        }
        query
    }

    /// Adds every field that does not order it yet, so that the order is total (CHT-4.6).
    pub(crate) fn order_totally(&mut self) {
        for field in 0..self.fields.len() {
            if self.order.iter().all(|(output, _)| *output != field) {
                self.order.push((field, false));
            }
        }
    }

    /// The most rows a small answer has with as many columns as this one.
    pub(crate) fn rows_of_a_small_answer(&self) -> usize {
        (MOST_CELLS / self.outputs().count().max(1)).min(ROWS_OF_A_STREAM - 1)
    }

    /// The format its result is asked in: `json` when it is small by construction, as `is_small`
    /// says, or its limit, or that it is one row; and `arrow` otherwise (CON-10.2, PRF-3.15).
    pub(crate) fn format(&self, is_small: bool) -> ResultFormat {
        let of_fields = self.fields.is_empty().then_some(1);
        let rows = self.limit.or(of_fields);
        let is_bounded = rows.is_some_and(|rows| rows <= self.rows_of_a_small_answer());
        if is_small || is_bounded {
            ResultFormat::Json
        } else {
            ResultFormat::Arrow
        }
    }

    /// The request that asks it, in `format`.
    ///
    /// # Errors
    ///
    /// As [`Clause::expression`].
    pub(crate) fn request(
        &self,
        format: ResultFormat,
        calendar: &GregorianCalendar,
    ) -> Result<Traced<QueryRequest>, Failure> {
        let names = self.output_names();
        let mut origins = Vec::new();
        let (fields, metrics) = names.split_at(self.fields.len());
        let mut members = Vec::new();
        for (member, kind, selected, names) in [
            ("dimensions", "field", &self.fields, fields),
            ("metrics", "metric", &self.metrics, metrics),
        ] {
            if !selected.is_empty() {
                let outputs = selected.iter().zip(names).enumerate();
                let written = outputs.map(|(position, (selected, name))| {
                    let place = format!("/query/{member}/{position}");
                    origins.push((place, selected.origin.clone()));
                    output(kind, selected.item.reference(), name)
                });
                members.push((member.to_owned(), Node::List(written.collect())));
            }
        }
        let (filters, more) = self.filters(calendar, &mut origins)?;
        if !filters.is_empty() {
            members.push(("filters".to_owned(), Node::List(filters)));
        }
        let extension = self.extension(more, &names, &mut origins);
        if !extension.is_empty() {
            members.push(("nonportable_extensions".to_owned(), of_menura(extension)));
        }
        let (contract, version) = CONTRACT;
        let body = object([
            ("contract", written(contract)),
            ("contract_version", written(version)),
            ("query", Node::Object(members)),
        ]);
        let request = QueryRequest { body, format };
        Ok(Traced { request, origins })
    }

    /// The conditions but its range: the only one the query itself takes, and those of the
    /// extension, since one text may read one dataset only (Menura QRY-3.4, QRY-4.4).
    fn filters(
        &self,
        calendar: &GregorianCalendar,
        origins: &mut Vec<(String, JsonPointer)>,
    ) -> Result<(Vec<Node>, Vec<Node>), Failure> {
        let mut filters = Vec::new();
        let mut more = Vec::new();
        for (position, clause) in self.clauses.iter().enumerate() {
            if Some(position) == self.range {
                continue;
            }
            let text = Node::Text(clause.expression(calendar)?);
            let place = if filters.is_empty() {
                filters.push(text);
                "/query/filters/0".to_owned()
            } else {
                more.push(text);
                format!("{EXTENSION}/filters/{}", more.len() - 1)
            };
            origins.push((place, clause.origin.clone()));
        }
        Ok((filters, more))
    }

    /// The members of the extension of Menura it uses.
    fn extension(
        &self,
        filters: Vec<Node>,
        names: &[String],
        origins: &mut Vec<(String, JsonPointer)>,
    ) -> Vec<(String, Node)> {
        let path = |path: &ChosenPath<'_>| {
            object([
                ("from", written(path.from)),
                ("to", written(path.to)),
                ("relationships", Node::List(vec![written(path.path)])),
            ])
        };
        let lists = [
            ("time_grains", self.grains(origins)),
            ("filters", filters),
            ("paths", self.paths.iter().map(path).collect()),
            ("order_by", self.written_order(names)),
        ];
        let used = lists.into_iter().filter(|(_, items)| !items.is_empty());
        let mut members: Vec<(String, Node)> = used
            .map(|(name, items)| (name.to_owned(), Node::List(items)))
            .collect();
        let limit = self.limit.and_then(|limit| i64::try_from(limit).ok());
        if let Some(limit) = limit.and_then(SafeInteger::new) {
            members.push(("limit".to_owned(), Node::Integer(limit)));
        }
        members.extend(self.written_range(origins));
        members
    }

    /// The levels its dates are cut to.
    fn grains(&self, origins: &mut Vec<(String, JsonPointer)>) -> Vec<Node> {
        let mut grains = Vec::new();
        for field in &self.fields {
            if let Some(grain) = field.grain {
                let place = format!("{EXTENSION}/time_grains/{}", grains.len());
                origins.push((place, field.origin.clone()));
                grains.push(object([
                    ("dimension", written(field.item.reference())),
                    ("grain", written(name_of(grain))),
                ]));
            }
        }
        grains
    }

    /// Its order, by the names of its outputs: no value always goes last.
    fn written_order(&self, names: &[String]) -> Vec<Node> {
        let key = |(output, is_descending): &(usize, bool)| {
            Some(object([
                ("output", written(names.get(*output)?)),
                (
                    "direction",
                    written(if *is_descending { "desc" } else { "asc" }),
                ),
                ("nulls", written("last")),
            ]))
        };
        self.order.iter().filter_map(key).collect()
    }

    /// Its range of dates, a member of the extension.
    fn written_range(&self, origins: &mut Vec<(String, JsonPointer)>) -> Option<(String, Node)> {
        let clause = self.clauses.get(self.range?)?;
        let days = self.days()?;
        let (from, to) = days.from.as_ref().zip(days.to.as_ref())?;
        origins.push((format!("{EXTENSION}/date_range"), clause.origin.clone()));
        let range = object([
            ("dimension", written(clause.field.reference())),
            ("from", written(from.as_str())),
            ("to", written(to.as_str())),
        ]);
        Some(("date_range".to_owned(), range))
    }
}

/// The output of `reference`, under `name` when that is not its own.
fn output(kind: &str, reference: &str, name: &str) -> Node {
    if name == output_of(reference) {
        written(reference)
    } else {
        object([(kind, written(reference)), ("alias", written(name))])
    }
}

/// The list of extensions with the one of Menura, whose members are `members` (Menura QRY-4).
fn of_menura(members: Vec<(String, Node)>) -> Node {
    let mut data = members;
    data.push(("namespace".to_owned(), written("menura")));
    data.extend(SafeInteger::new(1).map(|one| ("version".to_owned(), Node::Integer(one))));
    let extension = object([
        ("vendor_name", written("MENURA")),
        ("data", Node::Object(data)),
    ]);
    Node::List(vec![extension])
}

/// The name Menura gives the grain `unit` (Menura QRY-4.1).
const fn name_of(unit: CalendarUnit) -> &'static str {
    match unit {
        CalendarUnit::Day => "day",
        CalendarUnit::Week => "week",
        CalendarUnit::Month => "month",
        CalendarUnit::Quarter => "quarter",
        CalendarUnit::Year => "year",
    }
}
