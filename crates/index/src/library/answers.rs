//! What the library in the index may answer (STO-5.4): lists, search, "used in" and whether a
//! person may open a published version, always through the filters of the one who asks
//! (CON-16.4, CON-16.15), and never while the index is behind (STO-5.10).
//!
//! Every other check reads storage before its step is written (STO-5.4): the index offers no
//! answer for it. An entry whose announcement is not settled is answered from storage too
//! (STO-5.8).

use std::collections::BTreeSet;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_storage::sequence::{ContentName, SequenceName};

use super::entry::{EntryState, IndexedEntry};
use super::folders::FolderView;
use super::index::{Held, LibraryIndex};
use super::search::{SearchQuery, TextPlace};
use super::sequences::{ENTRIES_PREFIX, IndexedState};
use crate::follow::Follower;

/// The most entries of a page of search (STO-5.12, CON-16.4).
pub const SEARCH_PAGE: usize = 200;

/// How fresh the index is: the follower that feeds it (STO-5.8, STO-5.10).
pub trait Freshness {
    /// Whether the index may answer.
    ///
    /// # Errors
    ///
    /// `CYX_STO_INDEX_BEHIND` when the index is behind (STO-5.10).
    fn behind(&self) -> Result<(), Failure>;

    /// Whether an announcement of `sequence` is not settled: every check about it then reads
    /// storage (STO-5.8).
    fn is_unsettled(&self, sequence: &SequenceName) -> bool;
}

impl Freshness for Follower<'_> {
    fn behind(&self) -> Result<(), Failure> {
        Follower::behind(self)
    }

    fn is_unsettled(&self, sequence: &SequenceName) -> bool {
        Follower::is_unsettled(self, sequence)
    }
}

/// The one who asks, and what they may find (CON-16.4, CON-16.15). The roles and the catalog of
/// the person are the caller's; the index only applies them.
pub trait Viewer {
    /// Whether the person may view `entry`, given the folders and their grants (CON-16.4).
    fn may_view(&self, entry: &IndexedEntry, folders: &FolderView) -> bool;

    /// Whether a match on the text at `place` of `entry` counts for the person: not when
    /// Delivery would remove it for them (CON-16.15).
    fn counts_text(&self, entry: &IndexedEntry, place: TextPlace) -> bool;
}

/// A page of search: at most [`SEARCH_PAGE`] entries, in increasing byte order of `id`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchPage {
    /// The entries found.
    pub entries: Vec<IndexedEntry>,
    /// Whether entries after the last one of the page were found.
    pub more: bool,
}

/// Whether a person may open the published version of an entry (STO-5.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PublishedAnswer {
    /// Published, and the person may view it: its last published version.
    Published(ContentName),
    /// Not published, or not for this person: the same answer for both (PRI-8).
    NotPublished,
    /// The index may not say: the entry's announcement is not settled, so storage is read
    /// (STO-5.8).
    ReadStorage,
}

impl LibraryIndex {
    /// The entries the person may view, in the folder `folder`, or in every folder for `None`,
    /// in increasing byte order of `id` (STO-5.2, CON-16.4).
    ///
    /// # Errors
    ///
    /// `CYX_STO_INDEX_BEHIND` when the index is behind (STO-5.10); [`Failure::internal`] when the
    /// lock is broken.
    pub fn list(
        &self,
        freshness: &dyn Freshness,
        viewer: &dyn Viewer,
        folder: Option<&Identifier>,
    ) -> Result<Vec<IndexedEntry>, Failure> {
        freshness.behind()?;
        let held = self.lock()?;
        Ok(held
            .entries
            .values()
            .filter(|entry| folder.is_none_or(|folder| entry.folder == *folder))
            .filter(|entry| viewer.may_view(entry, &held.folders))
            .cloned()
            .collect())
    }

    /// The entries the person may view that use the library panel `id` (STO-5.2, CON-16.4), in
    /// increasing byte order of `id`.
    ///
    /// # Errors
    ///
    /// As [`LibraryIndex::list`].
    pub fn used_in(
        &self,
        freshness: &dyn Freshness,
        viewer: &dyn Viewer,
        id: &Identifier,
    ) -> Result<Vec<IndexedEntry>, Failure> {
        freshness.behind()?;
        let held = self.lock()?;
        Ok(held
            .entries
            .values()
            .filter(|entry| entry.uses.contains(id))
            .filter(|entry| viewer.may_view(entry, &held.folders))
            .cloned()
            .collect())
    }

    /// A page of the entries the person may view that match `query` (STO-5.12, CON-16.5,
    /// CON-16.15), after the entry `after` when given. An entry matches when a text of it that
    /// counts for the person holds the query, or when it uses an item of `catalog`: the
    /// references of the items of the person's catalog whose names match the query.
    ///
    /// # Errors
    ///
    /// As [`LibraryIndex::list`].
    pub fn search(
        &self,
        freshness: &dyn Freshness,
        viewer: &dyn Viewer,
        query: &SearchQuery,
        catalog: &BTreeSet<String>,
        after: Option<&Identifier>,
    ) -> Result<SearchPage, Failure> {
        freshness.behind()?;
        let held = self.lock()?;
        let candidates = held.trigrams.candidates(query);
        let mut found = held
            .entries
            .iter()
            .filter(|(id, _)| after.is_none_or(|after| id.as_str() > after.as_str()))
            .map(|(_, entry)| entry)
            .filter(|entry| {
                let by_text = candidates
                    .as_ref()
                    .is_none_or(|candidates| candidates.contains(entry.id.as_str()))
                    && entry
                        .texts
                        .matching(query)
                        .any(|place| viewer.counts_text(entry, place));
                by_text
                    || entry
                        .catalog
                        .iter()
                        .any(|reference| catalog.contains(reference))
            })
            .filter(|entry| viewer.may_view(entry, &held.folders));
        let entries: Vec<IndexedEntry> = found.by_ref().take(SEARCH_PAGE).cloned().collect();
        let more = found.next().is_some();
        Ok(SearchPage { entries, more })
    }

    /// The state of the entry `id` as the index holds it, its last step and its body, from
    /// which a list delivers the whole `ceyx.entry` (CON-64.1, CON-48.3); `None` when the index
    /// holds no such entry. The caller has the entry from [`LibraryIndex::list`], so the person
    /// may view it.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock is broken.
    pub fn entry_state(&self, id: &Identifier) -> Result<Option<IndexedState>, Failure> {
        let sequence = SequenceName::new(&format!("{ENTRIES_PREFIX}{}", id.as_str()))?;
        Ok(self.lock()?.states.get(&sequence).cloned())
    }

    /// The folder tree and the grants of each folder as the index holds them, for the filters
    /// of a list (CON-16.4).
    ///
    /// # Errors
    ///
    /// As [`LibraryIndex::list`].
    pub fn folder_view(&self, freshness: &dyn Freshness) -> Result<FolderView, Failure> {
        freshness.behind()?;
        Ok(self.lock()?.folders.clone())
    }

    /// Whether the person may open the published version of the entry `id` (STO-5.4).
    ///
    /// # Errors
    ///
    /// As [`LibraryIndex::list`].
    pub fn published(
        &self,
        freshness: &dyn Freshness,
        viewer: &dyn Viewer,
        id: &Identifier,
    ) -> Result<PublishedAnswer, Failure> {
        freshness.behind()?;
        let sequence = SequenceName::new(&format!("{ENTRIES_PREFIX}{}", id.as_str()))?;
        if freshness.is_unsettled(&sequence) {
            return Ok(PublishedAnswer::ReadStorage);
        }
        let held = self.lock()?;
        Ok(published_of(&held, viewer, id))
    }
}

/// Whether the person may open the published version of the entry `id`, from what `held` holds.
fn published_of(held: &Held, viewer: &dyn Viewer, id: &Identifier) -> PublishedAnswer {
    match held.entries.get(id.as_str()) {
        Some(entry) if viewer.may_view(entry, &held.folders) => match entry.state {
            EntryState::Published(content) => PublishedAnswer::Published(content),
            EntryState::Unpublished | EntryState::Trash(_) => PublishedAnswer::NotPublished,
        },
        _ => PublishedAnswer::NotPublished,
    }
}
