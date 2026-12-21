//! Lists and search of entries, answered from the index through the filters of the person who
//! asks (CON-16.4, CON-64.5, CON-65, STO-5.4).

use std::cmp::Ordering;
use std::collections::BTreeSet;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{EntryDocument, EntryStateKind, GrantsGrantsItem};
use ceyx_index::library::{
    FolderView, Freshness, IndexedEntry, LibraryIndex, SearchQuery, TextPlace, Viewer,
};
use ceyx_roles::{Action, Actions, Asker, Grant, Level, RoleGrants};
use ceyx_text::collation::Collation;

use super::document::{Received, deliver};
use super::place::{EntryPlace, left_of, place_in};
use super::state::{identity_of, state_of_body};
use crate::trash::trash_of;

/// The order of a list (CON-16.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListOrder {
    /// By name, in the collation of the interface language (CNV-4.3).
    Name,
    /// By last change, newest first.
    Changed,
}

/// What a list of `GET /entries` keeps (CON-64.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListFilter {
    /// Only the entries directly in this folder, or, in the trash bin, that came from it.
    pub folder: Option<Identifier>,
    /// Only the entries of this kind.
    pub kind: Option<EntryStateKind>,
    /// Only the entries in the trash bin, or only those out of it.
    pub trash: bool,
}

/// An entry of a list, with the key of its place in the order (CON-31.2).
#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    /// The order key: the name, or the instant of the last change.
    pub key: String,
    /// The entry as the person receives it.
    pub document: EntryDocument,
}

/// The person who asks, as the index applies them (CON-16.4, CON-65.2), with the folders
/// and grants of the index the answer is made with.
pub struct ListViewer<'a> {
    /// The session.
    asker: Asker<'a>,
    /// Which group grants which role.
    roles: &'a RoleGrants,
    /// The folder tree and the grants of the index.
    folders: FolderView,
}

impl<'a> ListViewer<'a> {
    /// The session `asker`, with the folders the index holds now.
    ///
    /// # Errors
    ///
    /// `CYX_STO_INDEX_BEHIND` when the index is behind (STO-5.10).
    pub fn new(
        asker: Asker<'a>,
        roles: &'a RoleGrants,
        index: &LibraryIndex,
        freshness: &dyn Freshness,
    ) -> Result<Self, Failure> {
        Ok(Self {
            asker,
            roles,
            folders: index.folder_view(freshness)?,
        })
    }
}

/// The grants of `items` as Roles takes them.
fn grants_of(items: &[GrantsGrantsItem]) -> Vec<Grant> {
    items
        .iter()
        .filter_map(|item| {
            Some(Grant {
                group: item.group.clone(),
                level: Level::from_name(item.level.as_str())?,
            })
        })
        .collect()
}

/// Where `entry` is, from what the index holds (STO-5.4).
fn place_of(entry: &IndexedEntry, folders: &FolderView, roles: &RoleGrants) -> EntryPlace {
    let folder_of = |id: &Identifier| folders.folder(id);
    let grants = |id: &Identifier| grants_of(folders.grants(id));
    let most = folders.folders().count();
    let live = |id: &Identifier| folders.folder(id).is_some_and(|folder| !folder.in_trash());
    match trash_of(entry.trash.as_ref(), &entry.folder, folder_of) {
        Some(trash) => {
            let left = live(&trash.from)
                .then(|| place_in(&trash.from, &folder_of, &grants, most))
                .flatten();
            EntryPlace::Trash {
                left: left_of(left, roles),
                trash,
            }
        }
        None if live(&entry.folder) => place_in(&entry.folder, &folder_of, &grants, most)
            .map_or(EntryPlace::Nowhere, EntryPlace::Folder),
        None => EntryPlace::Nowhere,
    }
}

impl ListViewer<'_> {
    /// The `may` of the person on `entry`, from the index.
    fn may_of(&self, entry: &IndexedEntry, folders: &FolderView) -> Actions {
        place_of(entry, folders, self.roles).may(&self.asker, self.roles)
    }
}

impl Viewer for ListViewer<'_> {
    fn may_view(&self, entry: &IndexedEntry, folders: &FolderView) -> bool {
        !self.may_of(entry, folders).is_empty()
    }

    fn counts_text(&self, entry: &IndexedEntry, place: TextPlace) -> bool {
        !matches!(place, TextPlace::Search(_))
            || self.may_of(entry, &self.folders).contains(Action::Edit)
    }
}

/// Whether `entry` is kept by `filter`, where it is in the trash bin or not (CON-64.5).
fn kept(entry: &IndexedEntry, place: &EntryPlace, filter: &ListFilter) -> bool {
    let trash = place.trash();
    let folder_matches = filter.folder.as_ref().is_none_or(|folder| match trash {
        Some(trash) => trash.from == *folder,
        None => entry.folder == *folder,
    });
    trash.is_some() == filter.trash
        && folder_matches
        && filter.kind.is_none_or(|kind| kind == entry.kind)
}

/// `entry` as the person receives it, from the state the index holds.
fn listed_of(
    index: &LibraryIndex,
    entry: &IndexedEntry,
    place: &EntryPlace,
    may: &Actions,
    order: ListOrder,
) -> Result<Option<Listed>, Failure> {
    let Some(state) = index.entry_state(&entry.id)? else {
        return Ok(None);
    };
    let stored = state_of_body(&state.body, &entry.id)?;
    let identity = identity_of(&state.body)?;
    let document = deliver(
        &stored,
        &Received {
            identity: &identity,
            may,
            trash: place.trash(),
            used_in: None,
        },
    )?;
    let key = match order {
        ListOrder::Name => entry.name.clone(),
        ListOrder::Changed => entry.changed.as_str().to_owned(),
    };
    Ok(Some(Listed { key, document }))
}

/// The order of two entries of a list: by name in `collation`, or newest change first; ties
/// broken by `id` (CON-16.4).
#[must_use]
pub fn order_of(
    order: ListOrder,
    collation: &Collation,
    left: (&str, &str),
    right: (&str, &str),
) -> Ordering {
    let by_key = match order {
        ListOrder::Name => collation.compare(left.0, right.0),
        ListOrder::Changed => right.0.cmp(left.0),
    };
    by_key.then_with(|| left.1.cmp(right.1))
}

/// Sorts `listed` in `order`.
fn sorted(mut listed: Vec<Listed>, order: ListOrder, collation: &Collation) -> Vec<Listed> {
    listed.sort_by(|left, right| {
        order_of(
            order,
            collation,
            (&left.key, left.document.id.as_str()),
            (&right.key, right.document.id.as_str()),
        )
    });
    listed
}

/// Every entry the person may view that `filter` keeps, whole, in `order` (CON-16.4,
/// CON-64.5): a person never receives what they may not view, nor a count of it.
///
/// # Errors
///
/// `CYX_STO_INDEX_BEHIND` when the index is behind (STO-5.10); `CYX_STO_CORRUPT` when a state
/// is damaged.
pub fn list_entries(
    index: &LibraryIndex,
    freshness: &dyn Freshness,
    viewer: &ListViewer<'_>,
    filter: &ListFilter,
    order: ListOrder,
    collation: &Collation,
) -> Result<Vec<Listed>, Failure> {
    let mut listed = Vec::new();
    for entry in index.list(freshness, viewer, None)? {
        let place = place_of(&entry, &viewer.folders, viewer.roles);
        if !kept(&entry, &place, filter) {
            continue;
        }
        let may = place.may(&viewer.asker, viewer.roles);
        listed.extend(listed_of(index, &entry, &place, &may, order)?);
    }
    Ok(sorted(listed, order, collation))
}

/// Every entry out of the trash bin the person may view whose name, description or tags match
/// `query`, or whose tab names and panel titles do for a person who receives the draft, of
/// `kind` when given, in the order `name` (CON-65.1, CON-65.2).
///
/// # Errors
///
/// As [`list_entries`].
pub fn search_entries(
    index: &LibraryIndex,
    freshness: &dyn Freshness,
    viewer: &ListViewer<'_>,
    query: &SearchQuery,
    kind: Option<EntryStateKind>,
    collation: &Collation,
) -> Result<Vec<Listed>, Failure> {
    let mut found = Vec::new();
    let mut after: Option<Identifier> = None;
    loop {
        let page = index.search(freshness, viewer, query, &BTreeSet::new(), after.as_ref())?;
        after = page.entries.last().map(|entry| entry.id.clone());
        found.extend(page.entries);
        if !page.more {
            break;
        }
    }
    let filter = ListFilter {
        folder: None,
        kind,
        trash: false,
    };
    let mut listed = Vec::new();
    for entry in found {
        let place = place_of(&entry, &viewer.folders, viewer.roles);
        if !kept(&entry, &place, &filter) {
            continue;
        }
        let may = place.may(&viewer.asker, viewer.roles);
        listed.extend(listed_of(index, &entry, &place, &may, ListOrder::Name)?);
    }
    Ok(sorted(listed, ListOrder::Name, collation))
}
