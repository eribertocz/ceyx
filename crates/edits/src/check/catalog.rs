//! The stage `catalog` (CON-36.3, CON-36.8): the definition against the catalog of the person. An
//! item that is not in it blocks: a catalog does not tell one that is gone from one the person may
//! not see (CON-6.10).

use std::collections::{BTreeMap, BTreeSet};

use ceyx_accipiter_client::CatalogItemKind;
use ceyx_contracts::document::{JsonPointer, Node};
use ceyx_contracts::generated::{CheckReportNeedKind, DashboardDocument, write_dashboard};
use ceyx_delivery::Catalog;

use super::form::own;
use super::found::{Found, Part};
use super::node::{at, identifier_in, items_at, member, text, walk};
use super::rule;

/// An item of the catalog.
#[derive(Clone, Copy)]
struct Item<'a> {
    /// Its name now.
    reference: &'a str,
    /// Its unit, when the model gives one.
    unit: Option<&'a str>,
}

/// The catalog of a person, as a definition names its items (CON-3.2).
#[derive(Default)]
pub(super) struct Items<'a> {
    /// The items with an `id`, by it.
    by_id: BTreeMap<&'a str, Item<'a>>,
    /// The items with an `id`, by their reference.
    identified: BTreeMap<&'a str, Item<'a>>,
    /// The items without one, by their reference.
    bare: BTreeMap<&'a str, Item<'a>>,
    /// The datasets that have a field among them.
    datasets: BTreeSet<&'a str>,
}

/// The metric that the item `item` of the panel `panel` shows (CON-3.9): one of a place, or that of a
/// comparison or a reference value.
fn metric_of<'a>(panel: &'a Node, item: &Node) -> Option<&'a Node> {
    if let Some(place) = text(item, "place") {
        let position = match member(item, "position") {
            Some(Node::Integer(position)) => usize::try_from(position.get()).ok()?,
            _ => 0,
        };
        let placed = items_at(panel, &["data", "places", place]).get(position)?;
        return member(placed, "metric");
    }
    let of_id = |item: &Node, name: &str| {
        let id = text(item, "id")?;
        let mut held = items_at(panel, &["data", name]).iter();
        held.find(|held| text(held, "id") == Some(id))
    };
    let against = of_id(item, "comparisons").or_else(|| of_id(item, "reference_values"))?;
    let constant = || member(member(against, "constant")?, "for");
    member(against, "metric").or_else(constant)
}

/// The metric whose unit a bound on the value of the item `item` of the panel `panel` has: that of
/// [`metric_of`], or of what a difference is taken of. The other calculations have no unit of a
/// metric.
fn bounded_metric<'a>(panel: &'a Node, item: &Node) -> Option<&'a Node> {
    let id = text(item, "id");
    let mut calculations = items_at(panel, &["data", "calculations"]).iter();
    let Some(calculation) = calculations.find(|held| id.is_some() && text(held, "id") == id) else {
        return metric_of(panel, item);
    };
    let is_difference = text(calculation, "kind") == Some("difference");
    let of = member(calculation, "of").filter(|_| is_difference)?;
    metric_of(panel, of)
}

impl<'a> Items<'a> {
    /// The items of `catalog`; none without one.
    pub(super) fn of(catalog: Option<&'a Catalog>) -> Self {
        let mut items = Self::default();
        for item in catalog.into_iter().flat_map(|catalog| &catalog.items) {
            let reference = item.reference.as_str();
            let held = Item {
                reference,
                unit: item.unit.as_deref(),
            };
            if item.kind == CatalogItemKind::Field
                && let Some((dataset, _)) = reference.rsplit_once('.')
            {
                items.datasets.insert(dataset);
            }
            let by_reference = if let Some(id) = &item.id {
                items.by_id.entry(id).or_insert(held);
                &mut items.identified
            } else {
                &mut items.bare
            };
            by_reference.entry(reference).or_insert(held);
        }
        items
    }

    /// The item that `node` names, an object with a `reference`: the names decide only when one of
    /// the two has no `id`, as everywhere a definition is read against a catalog.
    fn named(&self, node: &Node) -> Option<Item<'a>> {
        let reference = text(node, "reference")?;
        self.bare.get(reference).copied().or_else(|| {
            let id = text(node, "id");
            id.map_or_else(|| self.identified.get(reference), |id| self.by_id.get(id))
                .copied()
        })
    }

    /// Checks every item that `node`, of `part` at `base`, names, wherever it is; only the
    /// reference of a link names something else (CON-3.12).
    fn check_named(&self, node: &Node, (part, base): (&Part, &JsonPointer), found: &mut Found) {
        let kind = CheckReportNeedKind::CatalogItem;
        walk(node, base, "", &mut |node, pointer, name| {
            if name == "link" {
                return;
            }
            if let Some(reference) = text(node, "reference") {
                match self.named(node) {
                    None => found.lacks(rule::REFERENCE_BROKEN, kind, part, pointer),
                    Some(item) if item.reference != reference && member(node, "id").is_some() => {
                        found.add(rule::REFERENCE_RENAMED, part, pointer);
                    }
                    Some(_) => {}
                }
            }
            for (index, path) in items_at(node, &["paths"]).iter().enumerate() {
                // The datasets a path joins: Delivery withholds the panel without them (ROL-4.1).
                for end in ["from", "to"] {
                    if !text(path, end).is_some_and(|end| self.datasets.contains(end)) {
                        let pointer = pointer.property("paths").index(index).property(end);
                        found.lacks(rule::REFERENCE_BROKEN, kind, part, &pointer);
                    }
                }
            }
        });
    }

    /// Checks the panel `node`, `part` at `base`.
    pub(super) fn check_panel(&self, node: &Node, place: (&Part, &JsonPointer), found: &mut Found) {
        self.check_named(node, place, found);
        self.check_target_units(node, place, found);
        self.check_constant_units(node, place, found);
    }

    /// Checks that a target or a reference value that is a metric has the unit of the value
    /// (KPI-1.5). A unit the model does not give is not another one.
    fn check_target_units(
        &self,
        node: &Node,
        (part, base): (&Part, &JsonPointer),
        found: &mut Found,
    ) {
        let unit_of = |node: &Node| {
            let metric = member(node, "metric")?;
            self.named(metric)?.unit
        };
        let values = items_at(node, &["data", "places", "value"]);
        let units: Vec<&str> = values.iter().filter_map(unit_of).collect();
        for name in ["comparisons", "reference_values"] {
            for (index, against) in items_at(node, &["data", name]).iter().enumerate() {
                let is_one = name == "reference_values" || text(against, "kind") == Some("target");
                let unit = unit_of(against).filter(|_| is_one && !units.is_empty());
                if unit.is_some_and(|unit| !units.contains(&unit)) {
                    let pointer = at(base, &["data", name]).index(index).property("metric");
                    found.add(rule::TARGET_UNIT, part, &pointer);
                }
            }
        }
    }

    /// Checks that each constant of the author has the unit the catalog gives its metric, the bounds
    /// of a format rule on a value included (CON-3.9, CON-3.10). A constant without a `unit` was
    /// typed when the catalog gave none.
    fn check_constant_units(
        &self,
        node: &Node,
        (part, base): (&Part, &JsonPointer),
        found: &mut Found,
    ) {
        let mut check = |typed: &Node, metric: Option<&Node>, pointer: &JsonPointer| {
            let metric = metric.and_then(|metric| self.named(metric));
            if metric.is_some_and(|metric| metric.unit != text(typed, "unit")) {
                found.add(rule::CONSTANT_UNIT, part, &pointer.property("unit"));
            }
        };
        walk(node, base, "", &mut |node, pointer, name| {
            if name == "constant" {
                check(node, member(node, "for"), pointer);
            }
            let rules = items_at(node, &["look", "format_rules"]);
            for (index, rule) in rules.iter().enumerate() {
                if text(rule, "on") == Some("value") {
                    let metric = member(rule, "item").and_then(|item| bounded_metric(node, item));
                    let place = at(pointer, &["look", "format_rules"]).index(index);
                    check(rule, metric, &place);
                }
            }
        });
    }

    /// Checks what `dashboard` names besides its panels: its filters, choices and views, what its
    /// detail tabs receive and the fields with colors of their own.
    pub(super) fn check_dashboard(&self, dashboard: &DashboardDocument, found: &mut Found) {
        let node = write_dashboard(dashboard);
        let root = JsonPointer::root();
        for name in ["filters", "choices", "views"] {
            for (index, item) in items_at(&node, &[name]).iter().enumerate() {
                let part = own(identifier_in(item, "id").as_ref());
                let pointer = root.property(name).index(index);
                self.check_named(item, (&part, &pointer), found);
            }
        }
        for (index, tab) in items_at(&node, &["tabs"]).iter().enumerate() {
            let id = identifier_in(tab, "id");
            let part = Part {
                tab: id.clone(),
                panel: None,
                item: id,
            };
            let pointer = root.property("tabs").index(index);
            self.check_named(tab, (&part, &pointer), found);
        }
        for name in ["default_view", "look"] {
            if let Some(item) = member(&node, name) {
                self.check_named(item, (&own(None), &root.property(name)), found);
            }
        }
    }
}
