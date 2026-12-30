//! What the library in the index may answer (STO-5.4): lists, search, "used in" and whether a
//! person may open a published version, always through the filters of the one who asks
//! (CON-16.4, CON-16.15), and never while the index is behind (STO-5.10).
//!
//! Every other check reads storage before its step is written (STO-5.4): the index offers no
//! answer for it. An entry whose announcement is not settled is answered from storage too
//! (STO-5.8).

use std::sync::Arc;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_storage::sequence::{ContentName, SequenceName};

use super::catalog_items::CatalogItems;
use super::entries::Candidate;
use super::entry::{EntryHead, EntryState, FoundEntry, HeldEntry, IndexedEntry, state_in};
use super::folders::FolderView;
use super::index::{Held, LibraryIndex};
use super::search::{SearchQuery, TextPlace};
use super::sequences::{AnsweredState, ENTRIES_PREFIX};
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

    /// The folder tree and the grants read from storage, which decide in place of those of the
    /// index while a feed cannot be followed (STO-5.17); `None` while the index is trusted.
    ///
    /// # Errors
    ///
    /// `CYX_STO_INDEX_BEHIND` when they are needed and were not read.
    fn stored_access(&self) -> Result<Option<FolderView>, Failure> {
        Ok(None)
    }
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
    fn may_view(&self, entry: &EntryHead, folders: &FolderView) -> bool;

    /// Whether a match on the text at `place` of `entry` counts for the person: not when
    /// Delivery would remove it for them (CON-16.15).
    fn counts_text(&self, entry: &EntryHead, place: TextPlace) -> bool;

    /// Whether what `entry` holds of its dashboard may count for the person: the texts of its tabs
    /// and panels, of which [`Viewer::counts_text`] still decides each, and the items it uses. When
    /// it does not, they are not read.
    fn counts_search_texts(&self, _: &EntryHead) -> bool {
        true
    }
}

/// What a person searches (CON-16.5, CON-16.15).
#[derive(Clone, Copy, Debug)]
pub struct Search<'a> {
    /// The query.
    pub query: &'a SearchQuery,
    /// The items of their catalog whose names match the query: an entry that uses one is found.
    pub named: &'a CatalogItems,
}

/// What takes the entries of a list or of a search, and says first which it wants: an entry it
/// does not want is not read further.
pub trait Chooser {
    /// Whether `entry` would be taken. The person may view it; whether it matches a search is
    /// not known yet.
    fn wants(&self, entry: &FoundEntry) -> bool;

    /// Takes `entry`, which it wanted and which is of the list, or matches the search.
    fn take(&mut self, entry: FoundEntry);
}

impl Chooser for Vec<FoundEntry> {
    fn wants(&self, _: &FoundEntry) -> bool {
        true
    }

    fn take(&mut self, entry: FoundEntry) {
        self.push(entry);
    }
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
        let in_folder = folder.map(|folder| held.entries.of_folder(folder));
        every_or(&held, in_folder)
            .filter(|entry| folder.is_none_or(|folder| entry.head.folder == *folder))
            .filter(|entry| viewer.may_view(&entry.head, &held.folders))
            .map(|entry| IndexedEntry::of(entry))
            .collect()
    }

    /// Hands to `chooser` the entries the person may view that are in the folder `folder`, or in
    /// the trash bin after they left it, or every one for `None`: what a list delivers from
    /// (CON-64.5).
    ///
    /// # Errors
    ///
    /// As [`LibraryIndex::list`].
    pub fn list_found(
        &self,
        freshness: &dyn Freshness,
        viewer: &dyn Viewer,
        folder: Option<&Identifier>,
        chooser: &mut dyn Chooser,
    ) -> Result<(), Failure> {
        freshness.behind()?;
        let held = self.lock()?;
        for entry in every_or(&held, folder.map(|folder| held.entries.of_folder(folder))) {
            let found = HeldEntry::found(entry);
            if viewer.may_view(&entry.head, &held.folders) && chooser.wants(&found) {
                chooser.take(found);
            }
        }
        Ok(())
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
        held.entries
            .using(id)
            .into_iter()
            .filter(|entry| viewer.may_view(&entry.head, &held.folders))
            .map(|entry| IndexedEntry::of(entry))
            .collect()
    }

    /// A page of the entries the person may view that match `search` (STO-5.12, CON-16.5,
    /// CON-16.15), after the entry `after` when given. An entry matches when a text of it that
    /// counts for the person holds the query, or when it uses an item the query names.
    ///
    /// # Errors
    ///
    /// As [`LibraryIndex::list`].
    pub fn search(
        &self,
        freshness: &dyn Freshness,
        viewer: &dyn Viewer,
        search: Search<'_>,
        after: Option<&Identifier>,
    ) -> Result<SearchPage, Failure> {
        freshness.behind()?;
        let held = self.lock()?;
        let mut page = Vec::with_capacity(SEARCH_PAGE);
        let mut candidates = held.entries.candidates(search.query, search.named);
        candidates.sort_unstable_by_key(|found| found.entry.head.id.as_str());
        for candidate in candidates
            .into_iter()
            .filter(|found| after.is_none_or(|after| found.entry.head.id.as_str() > after.as_str()))
        {
            let entry = candidate.entry;
            if viewer.may_view(&entry.head, &held.folders)
                && matches(candidate, viewer, search.query)
            {
                if page.len() == SEARCH_PAGE {
                    return Ok(SearchPage {
                        entries: page,
                        more: true,
                    });
                }
                page.push(IndexedEntry::of(entry)?);
            }
        }
        Ok(SearchPage {
            entries: page,
            more: false,
        })
    }

    /// Hands to `chooser` every entry of the pages of [`LibraryIndex::search`] that it wants, in
    /// one reading of the index and in no order: what a search delivers from (CON-65.1). The
    /// texts of an entry it does not want are not read.
    ///
    /// # Errors
    ///
    /// As [`LibraryIndex::list`].
    pub fn search_found(
        &self,
        freshness: &dyn Freshness,
        viewer: &dyn Viewer,
        search: Search<'_>,
        chooser: &mut dyn Chooser,
    ) -> Result<(), Failure> {
        freshness.behind()?;
        let held = self.lock()?;
        for candidate in held.entries.candidates(search.query, search.named) {
            let found = HeldEntry::found(candidate.entry);
            if viewer.may_view(&candidate.entry.head, &held.folders)
                && chooser.wants(&found)
                && matches(candidate, viewer, search.query)
            {
                chooser.take(found);
            }
        }
        Ok(())
    }

    /// The state of the entry `id` as the index holds it, its last step and its body, from
    /// which a list delivers the whole `ceyx.entry` (CON-64.1, CON-48.3); `None` when the index
    /// holds no such entry. The caller has the entry from [`LibraryIndex::list`], so the person
    /// may view it.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock is broken or the state does not unpack, which it does.
    pub fn entry_state(&self, id: &Identifier) -> Result<Option<AnsweredState>, Failure> {
        let held = self
            .lock()?
            .entries
            .get(id.as_str())
            .map(|entry| entry.state());
        held.map(|state| {
            Ok(AnsweredState {
                number: state.number,
                body: state.body.step_body()?,
            })
        })
        .transpose()
    }

    /// The folder tree and the grants of each folder as the index holds them, for the filters
    /// of a list (CON-16.4), or as storage does while the index is not trusted (STO-5.17).
    ///
    /// # Errors
    ///
    /// As [`LibraryIndex::list`], and those of [`Freshness::stored_access`].
    pub fn folder_view(&self, freshness: &dyn Freshness) -> Result<FolderView, Failure> {
        freshness.behind()?;
        if let Some(stored) = freshness.stored_access()? {
            return Ok(stored);
        }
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
        published_of(&held, viewer, id)
    }
}

/// The entries `some`, in their order, or every entry `held` holds for `None`, in increasing byte
/// order of `id`.
fn every_or<'a>(
    held: &'a Held,
    some: Option<Vec<&'a Arc<HeldEntry>>>,
) -> Box<dyn Iterator<Item = &'a Arc<HeldEntry>> + 'a> {
    match some {
        Some(some) => Box::new(some.into_iter()),
        None => Box::new(held.entries.every()),
    }
}

/// Whether `candidate` matches (STO-5.12, CON-16.5, CON-16.15): a text of it that counts for
/// `viewer` holds `query`, or it uses an item the search names and its dashboard counts for them.
fn matches(candidate: Candidate<'_>, viewer: &dyn Viewer, query: &SearchQuery) -> bool {
    let (head, texts) = (&candidate.entry.head, &candidate.entry.texts);
    let counts = |place| viewer.counts_text(head, place);
    texts.matching_own(query).any(counts)
        || (viewer.counts_search_texts(head)
            && (candidate.uses_named || texts.matching_search(query).any(counts)))
}

/// Whether the person may open the published version of the entry `id`, from what `held` holds.
fn published_of(
    held: &Held,
    viewer: &dyn Viewer,
    id: &Identifier,
) -> Result<PublishedAnswer, Failure> {
    let Some(entry) = held.entries.get(id.as_str()) else {
        return Ok(PublishedAnswer::NotPublished);
    };
    if !viewer.may_view(&entry.head, &held.folders) {
        return Ok(PublishedAnswer::NotPublished);
    }
    Ok(match state_in(&entry.document()?)? {
        EntryState::Published(content) => PublishedAnswer::Published(content),
        EntryState::Unpublished | EntryState::Trash(_) => PublishedAnswer::NotPublished,
    })
}
