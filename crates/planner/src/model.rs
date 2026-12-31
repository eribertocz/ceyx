//! The model as the catalog of a person gives it.

use std::collections::HashMap;

use ceyx_accipiter_client::{Catalog, CatalogItem, CatalogItemKind};
use ceyx_contracts::document::Node;
use ceyx_dates::CalendarUnit;

use crate::names::dataset_of;
use crate::nodes::{items, member, text};

/// The unit of a percentage, as the catalog gives it (Menura BIZ-3.2, a unit of UCUM).
const PERCENTAGE: &str = "%";

/// What the values of a field or a metric are, as a filter and a calculation tell them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ValueKind {
    /// Texts.
    Text,
    /// Integers and decimals.
    Exact,
    /// Floats: Ceyx never computes with them (CON-1.27).
    Float,
    /// `true` and `false`.
    Boolean,
    /// Days.
    Date,
    /// Instants, which have a time zone.
    Instant,
    /// Dates and times of a clock, without a time zone.
    ClockTime,
    /// Any other, which no operator compares.
    Other,
}

/// How a definition names an item (CON-3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Named<'a> {
    /// Its reference.
    pub(crate) reference: &'a str,
    /// Its stable identifier.
    pub(crate) id: Option<&'a str>,
}

impl<'a> Named<'a> {
    /// The name the object `node` gives.
    pub(crate) fn read(node: &'a Node) -> Option<Self> {
        Some(Self {
            reference: text(node, "reference")?,
            id: text(node, "id"),
        })
    }
}

/// A metric or a field of the catalog. Two are the same when they are the same item.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Item<'a>(&'a CatalogItem);

impl PartialEq for Item<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.0.kind == other.0.kind && self.0.reference == other.0.reference
    }
}

impl<'a> Item<'a> {
    /// The name Menura's query takes it by.
    pub(crate) fn reference(self) -> &'a str {
        &self.0.reference
    }

    /// Its label, or its `reference` when the catalog gives none (CON-10.7).
    pub(crate) fn label(self) -> &'a str {
        self.0.label.as_deref().unwrap_or(&self.0.reference)
    }

    /// Its unit.
    pub(crate) fn unit(self) -> Option<&'a str> {
        self.0.unit.as_deref()
    }

    /// Whether its values are percentages (KPI-1.4).
    pub(crate) fn is_percentage(self) -> bool {
        self.unit() == Some(PERCENTAGE)
    }

    /// What its values are.
    pub(crate) fn values(self) -> ValueKind {
        let logical = member(&self.0.as_read, "type");
        match logical.and_then(|logical| text(logical, "kind")) {
            Some("text") => ValueKind::Text,
            Some("integer" | "decimal") => ValueKind::Exact,
            Some("float") => ValueKind::Float,
            Some("boolean") => ValueKind::Boolean,
            Some("date") => ValueKind::Date,
            Some("timestamp") => {
                let zone = logical.and_then(|logical| member(logical, "with_time_zone"));
                if zone == Some(&Node::Boolean(true)) {
                    ValueKind::Instant
                } else {
                    ValueKind::ClockTime
                }
            }
            _ => ValueKind::Other,
        }
    }

    /// Whether its values are of a time that passes, so that a range of days is one of them.
    pub(crate) fn has_days(self) -> bool {
        matches!(
            self.values(),
            ValueKind::Date | ValueKind::Instant | ValueKind::ClockTime
        )
    }

    /// The level its periods have, `asked` by the author or the reader. Without one, days: an instant
    /// needs a level (Menura CTX-3.1), and a date is already a day.
    pub(crate) fn level(self, asked: Option<CalendarUnit>) -> Option<CalendarUnit> {
        self.has_days()
            .then_some(asked.unwrap_or(CalendarUnit::Day))
    }

    /// The level Menura has to cut it to: none for the days of a date.
    pub(crate) fn grain(self, asked: Option<CalendarUnit>) -> Option<CalendarUnit> {
        let level = self.level(asked)?;
        (asked.is_some() || self.values() != ValueKind::Date).then_some(level)
    }

    /// Its dataset, for a field.
    pub(crate) fn dataset(self) -> Option<&'a str> {
        dataset_of(&self.0.reference)
    }

    /// Whether a metric can be asked by the fields of `dataset`.
    fn reaches(self, dataset: &str) -> bool {
        let reached = items(&self.0.as_read, "reachable_datasets");
        reached
            .iter()
            .any(|name| *name == Node::Text(dataset.to_owned()))
    }
}

/// The items of the catalog of a person, by their names.
#[derive(Debug)]
pub(crate) struct Model<'a> {
    /// The items that have an identifier.
    by_id: HashMap<(bool, &'a str), Item<'a>>,
    /// Every item.
    by_reference: HashMap<(bool, &'a str), Item<'a>>,
}

impl<'a> Model<'a> {
    /// The items of `catalog`.
    pub(crate) fn new(catalog: &'a Catalog) -> Self {
        let is_metric = |item: &CatalogItem| item.kind == CatalogItemKind::Metric;
        let with_id = |item: &'a CatalogItem| {
            let id = item.id.as_deref()?;
            Some(((is_metric(item), id), Item(item)))
        };
        let with_reference =
            |item: &'a CatalogItem| ((is_metric(item), item.reference.as_str()), Item(item));
        Self {
            by_id: catalog.items.iter().filter_map(with_id).collect(),
            by_reference: catalog.items.iter().map(with_reference).collect(),
        }
    }

    /// The metric named `name`: by its identifier first, so that one renamed goes on (CON-3.2).
    pub(crate) fn metric(&self, name: Named<'_>) -> Option<Item<'a>> {
        self.item(true, name)
    }

    /// The field named `name`.
    pub(crate) fn field(&self, name: Named<'_>) -> Option<Item<'a>> {
        self.item(false, name)
    }

    /// The item of a kind named `name`.
    fn item(&self, is_metric: bool, name: Named<'_>) -> Option<Item<'a>> {
        let by_id = name.id.and_then(|id| self.by_id.get(&(is_metric, id)));
        by_id
            .or_else(|| self.by_reference.get(&(is_metric, name.reference)))
            .copied()
    }
}

/// What the data of a panel has: a filter on another field does not apply to it (DSH-2.21).
#[derive(Clone, Debug, Default)]
pub(crate) struct Reach<'a> {
    /// Its metrics: a field is in its data when every one of them can be asked by it.
    pub(crate) metrics: Vec<Item<'a>>,
    /// Its fields, which say it when it has no metric.
    pub(crate) fields: Vec<Item<'a>>,
}

impl Reach<'_> {
    /// Whether the data of the panel has `field`.
    pub(crate) fn has(&self, field: Item<'_>) -> bool {
        field.dataset().is_some_and(|dataset| {
            if self.metrics.is_empty() {
                let mut datasets = self.fields.iter().map(|field| field.dataset());
                datasets.any(|other| other == Some(dataset))
            } else {
                self.metrics.iter().all(|metric| metric.reaches(dataset))
            }
        })
    }
}
