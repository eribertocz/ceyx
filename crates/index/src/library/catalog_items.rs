//! The items of the catalog of a person, as an item that a dashboard names is found in them
//! (CON-3.2).

use std::collections::BTreeSet;

/// Items of the catalog of a person, each by its `reference` and, when the model gives one, its
/// `id`.
///
/// An item named with an `id` is the one with that `id`, whatever its name is now. The names decide
/// only when one of the two has no `id`: two items of the same name and different `id` are two
/// items, and one may be hidden from the person.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CatalogItems {
    /// Every `id`.
    ids: BTreeSet<String>,
    /// The references of the items with an `id`.
    identified: BTreeSet<String>,
    /// The references of the items without one.
    bare: BTreeSet<String>,
}

impl CatalogItems {
    /// The items `items`, each its `reference` and its `id`.
    ///
    /// ```
    /// use ceyx_index::library::CatalogItems;
    ///
    /// let items = CatalogItems::new([("SALES", Some("m_1")), ("STORE.REGION", None)]);
    /// assert!(items.holds("OLD_NAME_OF_SALES", Some("m_1")));
    /// assert!(items.holds("SALES", None));
    /// assert!(items.holds("STORE.REGION", Some("d_9")));
    /// assert!(!items.holds("SALES", Some("m_2")));
    /// ```
    #[must_use]
    pub fn new<'a>(items: impl IntoIterator<Item = (&'a str, Option<&'a str>)>) -> Self {
        let mut held = Self::default();
        for (reference, id) in items {
            held.add(reference, id);
        }
        held
    }

    /// Adds the item `reference` with the `id` `id`.
    pub(super) fn add(&mut self, reference: &str, id: Option<&str>) {
        let references = if let Some(id) = id {
            self.ids.insert(id.to_owned());
            &mut self.identified
        } else {
            &mut self.bare
        };
        references.insert(reference.to_owned());
    }

    /// Whether the item a definition names by `reference` and `id` is one of them.
    #[must_use]
    pub fn holds(&self, reference: &str, id: Option<&str>) -> bool {
        self.bare.contains(reference)
            || id.map_or_else(
                || self.identified.contains(reference),
                |id| self.ids.contains(id),
            )
    }

    /// The parts, for what is found by each: every `id`, the references of the items with one, and
    /// the references of those without.
    pub(super) const fn parts(&self) -> [&BTreeSet<String>; 3] {
        [&self.ids, &self.identified, &self.bare]
    }
}
