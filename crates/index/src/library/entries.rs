//! The entries the index holds, each under a number, and which of them hold a thing: a folder,
//! a library panel, a catalog item, a trigram of their texts (STO-5.2, STO-5.12). A list, "used
//! in" and search read only the entries they may find (STO-12.5).

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;
use std::sync::Arc;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::EntryStateDocument;
use ceyx_storage::sequence::StepNumber;

use super::entry::HeldEntry;
use super::folders::map_bytes;
use super::postings::Postings;
use super::search::{SearchQuery, TrigramIndex};
use super::sequences::IndexedState;

/// An entry read from its state, with what it is found by: made without the index, so that
/// many are made at once.
pub(super) struct ReadEntry {
    /// The entry.
    entry: HeldEntry,
    /// The trigrams of its texts, in increasing order.
    trigrams: Vec<u64>,
    /// What it is found by besides them.
    links: Links,
}

/// What an entry is found by besides its trigrams, each once.
struct Links {
    /// Its folder, and the one it left when it is in the trash bin.
    folders: BTreeSet<String>,
    /// The library panels it uses.
    uses: BTreeSet<String>,
    /// The references of the catalog items it uses.
    catalog: BTreeSet<String>,
}

impl Links {
    /// What the entry of `document` is found by.
    fn of(document: EntryStateDocument) -> Self {
        let left = document.trash.map(|trash| trash.from);
        Self {
            folders: std::iter::once(document.folder)
                .chain(left)
                .map(|folder| folder.as_str().to_owned())
                .collect(),
            uses: document
                .uses
                .into_iter()
                .flatten()
                .map(|panel| panel.id.as_str().to_owned())
                .collect(),
            catalog: document
                .search
                .and_then(|search| search.catalog)
                .into_iter()
                .flatten()
                .map(|item| item.reference)
                .collect(),
        }
    }
}

impl ReadEntry {
    /// The entry whose state is `state`.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when the body is not a `ceyx.entry_state`, or names a content badly.
    pub(super) fn of(state: &IndexedState) -> Result<Self, Failure> {
        let (entry, document) = HeldEntry::read(state)?;
        Ok(Self {
            trigrams: entry.texts.trigrams(),
            links: Links::of(document),
            entry,
        })
    }

    /// The last step of its sequence it was read with.
    pub(super) const fn last_step(&self) -> StepNumber {
        self.entry.last_step
    }

    /// Its `id`.
    pub(super) const fn id(&self) -> &Identifier {
        &self.entry.head.id
    }
}

/// The entries that hold each thing of a kind, by its text.
#[derive(Debug, Default)]
struct HeldBy(BTreeMap<String, Postings>);

impl HeldBy {
    /// Adds the entry `number` under each of `things`.
    fn add(&mut self, number: u32, things: BTreeSet<String>) {
        for thing in things {
            self.0.entry(thing).or_default().add(number);
        }
    }

    /// Removes the entry `number` from each of `things`.
    fn remove(&mut self, number: u32, things: &BTreeSet<String>) {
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
    fn of(&self, thing: &str) -> impl Iterator<Item = u32> + '_ {
        self.0.get(thing).into_iter().flat_map(Postings::numbers)
    }

    /// The bytes it takes, counted for the memory of the index.
    fn bytes(&self) -> usize {
        map_bytes::<String, Postings>(self.0.len())
            + self
                .0
                .iter()
                .map(|(thing, entries)| thing.capacity() + entries.bytes())
                .sum::<usize>()
    }
}

/// The entries of the index.
#[derive(Debug, Default)]
pub(super) struct Entries {
    /// Each entry, at its number; a number no entry has is taken by the next one.
    held: Vec<Option<Arc<HeldEntry>>>,
    /// The bytes those entries take, kept as they come and go: who asks for the memory of the index
    /// never holds its lock while every entry is read (ADM-6.10).
    held_bytes: usize,
    /// The numbers no entry has.
    free: Vec<u32>,
    /// The number of each entry, by `id`.
    numbers: BTreeMap<String, u32>,
    /// The entries of each folder, and those in the trash bin that left it.
    folders: HeldBy,
    /// The entries that use each library panel.
    uses: HeldBy,
    /// The entries that use each catalog item.
    catalog: HeldBy,
    /// The entries of each trigram.
    trigrams: TrigramIndex,
}

impl Entries {
    /// Keeps `read`, in place of what the index held of the same entry.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when there are more entries than numbers.
    pub(super) fn keep(&mut self, read: ReadEntry) -> Result<(), Failure> {
        let ReadEntry {
            entry,
            trigrams,
            links,
        } = read;
        let id = entry.head.id.as_str();
        let number = if let Some(number) = self.numbers.get(id).copied() {
            let before = self.unlink(number)?;
            let before = before.map(|before| before.texts.trigrams());
            self.trigrams
                .change(number, &before.unwrap_or_default(), &trigrams);
            number
        } else {
            let number = self.new_number()?;
            self.numbers.insert(id.to_owned(), number);
            self.trigrams.add(number, &trigrams);
            number
        };
        self.folders.add(number, links.folders);
        self.uses.add(number, links.uses);
        self.catalog.add(number, links.catalog);
        let bytes = size_of_entry(&entry);
        *self.place(number)? = Some(Arc::new(entry));
        self.held_bytes += bytes;
        Ok(())
    }

    /// Drops the entry `id`, if the index holds it.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when its state does not unpack, which it does.
    pub(super) fn drop_entry(&mut self, id: &Identifier) -> Result<(), Failure> {
        if let Some(number) = self.numbers.remove(id.as_str()) {
            if let Some(before) = self.unlink(number)? {
                self.trigrams.change(number, &before.texts.trigrams(), &[]);
            }
            self.free.push(number);
        }
        Ok(())
    }

    /// Takes the entry `number` out, and out of what it is found by besides its trigrams.
    fn unlink(&mut self, number: u32) -> Result<Option<Arc<HeldEntry>>, Failure> {
        let Some(before) = self.place(number)?.take() else {
            return Ok(None);
        };
        self.held_bytes = self.held_bytes.saturating_sub(size_of_entry(&before));
        let links = Links::of(before.document()?);
        self.folders.remove(number, &links.folders);
        self.uses.remove(number, &links.uses);
        self.catalog.remove(number, &links.catalog);
        Ok(Some(before))
    }

    /// A number no entry has.
    fn new_number(&mut self) -> Result<u32, Failure> {
        if let Some(number) = self.free.pop() {
            return Ok(number);
        }
        let number = u32::try_from(self.held.len()).map_err(|_| Failure::internal())?;
        self.held.push(None);
        Ok(number)
    }

    /// The place of the entry `number`.
    fn place(&mut self, number: u32) -> Result<&mut Option<Arc<HeldEntry>>, Failure> {
        usize::try_from(number)
            .ok()
            .and_then(|number| self.held.get_mut(number))
            .ok_or_else(Failure::internal)
    }

    /// The entry `number`.
    fn at(&self, number: u32) -> Option<&Arc<HeldEntry>> {
        self.held.get(usize::try_from(number).ok()?)?.as_ref()
    }

    /// The entry `id`.
    pub(super) fn get(&self, id: &str) -> Option<&Arc<HeldEntry>> {
        self.at(*self.numbers.get(id)?)
    }

    /// The `id`s of the entries after `after`, or from the first, in increasing byte order.
    pub(super) fn ids_after(&self, after: Option<&str>) -> impl Iterator<Item = &str> {
        let from = after.map_or(Bound::Unbounded, Bound::Excluded);
        let ids = self.numbers.range::<str, _>((from, Bound::Unbounded));
        ids.map(|(id, _)| id.as_str())
    }

    /// Every entry, in increasing byte order of `id`.
    pub(super) fn every(&self) -> impl Iterator<Item = &Arc<HeldEntry>> {
        self.numbers.values().filter_map(|number| self.at(*number))
    }

    /// The entries `numbers`, each given once, in increasing byte order of `id`.
    fn sorted(&self, numbers: impl Iterator<Item = u32>) -> Vec<&Arc<HeldEntry>> {
        by_id(numbers.filter_map(|number| self.at(number)).collect())
    }

    /// The entries in the folder `folder`, and those in the trash bin that left it, in
    /// increasing byte order of `id`.
    pub(super) fn of_folder(&self, folder: &Identifier) -> Vec<&Arc<HeldEntry>> {
        self.sorted(self.folders.of(folder.as_str()))
    }

    /// The entries that use the library panel `panel`, in increasing byte order of `id`.
    pub(super) fn using(&self, panel: &Identifier) -> Vec<&Arc<HeldEntry>> {
        self.sorted(self.uses.of(panel.as_str()))
    }

    /// The entries that `query` may match, or that use an item of `catalog`, each once and in no
    /// order; `None`, meaning every entry, when the query is shorter than a trigram.
    pub(super) fn candidates(
        &self,
        query: &SearchQuery,
        catalog: &BTreeSet<String>,
    ) -> Option<Vec<&Arc<HeldEntry>>> {
        let mut numbers = self.trigrams.candidates(query)?;
        numbers.extend(catalog.iter().flat_map(|item| self.catalog.of(item)));
        numbers.sort_unstable();
        numbers.dedup();
        Some(
            numbers
                .into_iter()
                .filter_map(|number| self.at(number))
                .collect(),
        )
    }

    /// Whether `entry` uses an item of `catalog`.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when its state does not unpack, which it does.
    pub(super) fn uses_one_of(
        entry: &HeldEntry,
        catalog: &BTreeSet<String>,
    ) -> Result<bool, Failure> {
        if catalog.is_empty() {
            return Ok(false);
        }
        let used = Links::of(entry.document()?).catalog;
        Ok(!used.is_disjoint(catalog))
    }

    /// How many entries it holds.
    pub(super) fn count(&self) -> usize {
        self.numbers.len()
    }

    /// The bytes the entries take, with the room they keep, counted for the memory of the index
    /// (STO-12.22).
    pub(super) fn bytes(&self) -> usize {
        self.held.capacity() * std::mem::size_of::<Option<Arc<HeldEntry>>>()
            + self.free.capacity() * std::mem::size_of::<u32>()
            + self.held_bytes
            + map_bytes::<String, u32>(self.numbers.len())
            + self.numbers.keys().map(String::capacity).sum::<usize>()
            + self.folders.bytes()
            + self.uses.bytes()
            + self.catalog.bytes()
            + self.trigrams.bytes()
    }
}

/// The bytes `entry` takes.
fn size_of_entry(entry: &HeldEntry) -> usize {
    std::mem::size_of::<HeldEntry>() + entry.bytes()
}

/// `entries` in increasing byte order of `id`.
pub(super) fn by_id(mut entries: Vec<&Arc<HeldEntry>>) -> Vec<&Arc<HeldEntry>> {
    entries.sort_unstable_by(|left, right| left.head.id.as_str().cmp(right.head.id.as_str()));
    entries
}
