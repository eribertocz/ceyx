//! What a person may see of the model: the items of their catalog (ROL-4.1, PRI-6).

use std::collections::BTreeSet;

use ceyx_accipiter_client::{Catalog, CatalogItemKind};
use ceyx_contracts::document::Node;
use ceyx_index::library::{CatalogItems, SearchQuery};
use ceyx_text::search::SearchForm;

use crate::tree::{items, member, text};

/// What a person may see, as a definition names it.
pub(crate) struct Seen {
    /// The metrics and the fields.
    items: CatalogItems,
    /// The datasets that have a field among them.
    datasets: BTreeSet<String>,
}

impl Seen {
    /// What the person of `catalog` may see; nothing without one (PRI-6).
    pub(crate) fn of(catalog: Option<&Catalog>) -> Self {
        let datasets = catalog
            .into_iter()
            .flat_map(|catalog| &catalog.items)
            .filter(|item| item.kind == CatalogItemKind::Field)
            .filter_map(|item| item.reference.rsplit_once('.'))
            .map(|(dataset, _)| dataset.to_owned())
            .collect();
        Self {
            items: items_of(catalog),
            datasets,
        }
    }

    /// Whether the item named by `reference` and `id` is one of the person's (CON-3.2).
    pub(crate) fn item(&self, reference: &str, id: Option<&str>) -> bool {
        self.items.holds(reference, id)
    }

    /// Whether `node` names something the person may not see.
    pub(crate) fn hides_in(&self, node: &Node) -> bool {
        let mut hidden = BTreeSet::new();
        self.collect_hidden(node, &mut hidden);
        !hidden.is_empty()
    }

    /// Adds to `hidden` the names and the identifiers that `node` gives of what the person may not
    /// see. Every object with a text `reference` names a catalog item (CON-3.2), wherever it is, so
    /// that a place added to a contract is covered from the first day; only the reference of a link
    /// (CON-3.12) names something else.
    pub(crate) fn collect_hidden(&self, node: &Node, hidden: &mut BTreeSet<String>) {
        match node {
            Node::Object(members) => {
                if let Some(reference) = text(node, "reference") {
                    let id = text(node, "id");
                    if !self.item(reference, id) {
                        hidden.insert(reference.to_owned());
                        hidden.extend(id.map(str::to_owned));
                    }
                }
                self.collect_datasets(node, hidden);
                for (name, value) in members {
                    if name != "link" {
                        self.collect_hidden(value, hidden);
                    }
                }
            }
            Node::List(list) => list
                .iter()
                .for_each(|item| self.collect_hidden(item, hidden)),
            _ => {}
        }
    }

    /// Adds to `hidden` the datasets that the `paths` of `node` name (CON-3.9) and the person has no
    /// field of, with the name of the path between them.
    fn collect_datasets(&self, node: &Node, hidden: &mut BTreeSet<String>) {
        for path in items(node, "paths") {
            let ends = ["from", "to"].map(|end| text(path, end).unwrap_or_default());
            let outside = ends.iter().filter(|end| !self.datasets.contains(**end));
            let before = hidden.len();
            hidden.extend(outside.map(|end| (*end).to_owned()));
            if hidden.len() > before
                && let Some(name) = text(path, "path")
            {
                hidden.insert(name.to_owned());
            }
        }
    }
}

/// The items of `catalog` as search and the count of broken references read them; none without a
/// catalog.
#[must_use]
pub fn items_of(catalog: Option<&Catalog>) -> CatalogItems {
    CatalogItems::new(
        catalog
            .into_iter()
            .flat_map(|catalog| &catalog.items)
            .map(|item| (item.reference.as_str(), item.id.as_deref())),
    )
}

/// The items of `catalog` whose name matches `query`: its `reference`, or its `label` in the
/// language of the catalog, compared as CNV-4 says (CON-16.5, CON-16.15). Nothing tells of an item
/// the catalog does not have.
#[must_use]
pub fn named_in(catalog: Option<&Catalog>, query: &SearchQuery) -> CatalogItems {
    let matches = |name: &str| SearchForm::of(name).as_str().contains(query.as_str());
    CatalogItems::new(
        catalog
            .into_iter()
            .flat_map(|catalog| &catalog.items)
            .filter(|item| matches(&item.reference) || item.label.as_deref().is_some_and(matches))
            .map(|item| (item.reference.as_str(), item.id.as_deref())),
    )
}

/// Whether `left` and `right` both name a catalog item, and the same one
/// (CON-3.2).
pub(crate) fn same_item(left: Option<&Node>, right: Option<&Node>) -> bool {
    let (Some(left), Some(right)) = (left, right) else {
        return false;
    };
    match (text(left, "id"), text(right, "id")) {
        (Some(left), Some(right)) => left == right,
        _ => member(left, "reference") == member(right, "reference"),
    }
}
