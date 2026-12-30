//! The entries that hold each thing of a kind: a folder, a library panel, a catalog item
//! (STO-5.2).

use std::collections::{BTreeMap, BTreeSet};

use super::catalog_items::CatalogItems;
use super::folders::map_bytes;
use super::postings::Postings;

/// The entries that hold each thing of a kind, by its text.
#[derive(Debug, Default)]
pub(super) struct HeldBy(BTreeMap<String, Postings>);

impl HeldBy {
    /// Adds the entry `number` under each of `things`.
    pub(super) fn add(&mut self, number: u32, things: &BTreeSet<String>) {
        for thing in things {
            if let Some(entries) = self.0.get_mut(thing) {
                entries.add(number);
            } else {
                self.0.entry(thing.clone()).or_default().add(number);
            }
        }
    }

    /// Removes the entry `number` from each of `things`.
    pub(super) fn remove(&mut self, number: u32, things: &BTreeSet<String>) {
        for thing in things {
            if let Some(entries) = self.0.get_mut(thing) {
                entries.remove(number);
                if entries.is_empty() {
                    self.0.remove(thing);
                }
            }
        }
    }

    /// The entries that hold `thing`.
    pub(super) fn of(&self, thing: &str) -> impl Iterator<Item = u32> + '_ {
        self.0.get(thing).into_iter().flat_map(Postings::numbers)
    }

    /// The bytes it takes, counted for the memory of the index.
    pub(super) fn bytes(&self) -> usize {
        map_bytes::<String, Postings>(self.0.len())
            + self
                .0
                .iter()
                .map(|(thing, entries)| thing.capacity() + entries.bytes())
                .sum::<usize>()
    }
}

/// The entries that use each catalog item, found as [`CatalogItems::holds`] says.
#[derive(Debug, Default)]
pub(super) struct UsedItems {
    /// By the `id` of the item used.
    ids: HeldBy,
    /// By the reference of an item used with its `id`.
    identified: HeldBy,
    /// By the reference of an item used without one.
    bare: HeldBy,
}

impl UsedItems {
    /// Adds the entry `number`, which uses `used`.
    pub(super) fn add(&mut self, number: u32, used: &CatalogItems) {
        let [ids, identified, bare] = used.parts();
        self.ids.add(number, ids);
        self.identified.add(number, identified);
        self.bare.add(number, bare);
    }

    /// Removes the entry `number`, which used `used`.
    pub(super) fn remove(&mut self, number: u32, used: &CatalogItems) {
        let [ids, identified, bare] = used.parts();
        self.ids.remove(number, ids);
        self.identified.remove(number, identified);
        self.bare.remove(number, bare);
    }

    /// The entries that use one of `items`, in increasing order, each once. Only what `items` holds
    /// is looked up: the time tells nothing of an item the person does not have (CON-16.15).
    pub(super) fn of(&self, items: &CatalogItems) -> Vec<u32> {
        let [ids, identified, bare] = items.parts();
        let by_id = ids.iter().flat_map(|id| self.ids.of(id));
        let without = identified.iter().chain(bare);
        let by_name = without.flat_map(|reference| self.bare.of(reference));
        let by_old_name = bare
            .iter()
            .flat_map(|reference| self.identified.of(reference));
        let mut numbers: Vec<u32> = by_id.chain(by_name).chain(by_old_name).collect();
        numbers.sort_unstable();
        numbers.dedup();
        numbers
    }

    /// The bytes they take, counted for the memory of the index.
    pub(super) fn bytes(&self) -> usize {
        self.ids.bytes() + self.identified.bytes() + self.bare.bytes()
    }
}
