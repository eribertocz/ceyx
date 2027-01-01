//! Lists and search of entries, answered from the index through the filters of the person who
//! asks (CON-16.4, CON-64.5, CON-65, STO-5.4).

use std::cmp::Ordering;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{EntryDocument, EntryStateKind};
use ceyx_index::library::{Chooser, EntryHead, FoundEntry, Freshness, LibraryIndex, Search};
use ceyx_text::collation::Collation;

use super::document::{Received, deliver};
use super::viewer::ListViewer;
use crate::trash::EntryTrash;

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

/// The page of a list to answer: what comes after a place in its order, and how much of it
/// (CON-31.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListPage<'a> {
    /// The order key and the `id` after which it starts, `None` for the first page.
    pub after: Option<(&'a str, &'a str)>,
    /// The most entries.
    pub limit: usize,
}

/// The entries of a page of a list, in its order, and whether more come after them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListedPage {
    /// The entries.
    pub entries: Vec<Listed>,
    /// Whether more come after the last one.
    pub more: bool,
}

/// Whether `entry` is kept by `filter`, where it is in the trash bin or not (CON-64.5).
fn kept(entry: &EntryHead, trash: Option<&EntryTrash>, filter: &ListFilter) -> bool {
    let folder_matches = filter.folder.as_ref().is_none_or(|folder| match trash {
        Some(trash) => trash.from == *folder,
        None => entry.folder == *folder,
    });
    trash.is_some() == filter.trash
        && folder_matches
        && filter.kind.is_none_or(|kind| kind == entry.kind)
}

/// The key of `entry` in `order` (CON-16.4).
fn key_of(entry: &FoundEntry, order: ListOrder) -> &str {
    match order {
        ListOrder::Name => entry.name(),
        ListOrder::Changed => entry.changed(),
    }
}

/// The place of `entry` in `order`: its key and its `id` (CON-31.2).
fn place_of(entry: &FoundEntry, order: ListOrder) -> (&str, &str) {
    (key_of(entry, order), entry.head().id.as_str())
}

/// `entry` as the person receives it, with its key in `order`.
fn listed_of(
    viewer: &ListViewer<'_>,
    entry: &FoundEntry,
    order: ListOrder,
) -> Result<Listed, Failure> {
    let placed = viewer.placed(entry.head());
    let document = deliver(
        &entry.state()?,
        &Received {
            identity: &entry.identity()?,
            may: &placed.may,
            trash: placed.trash.as_ref(),
            used_in: None,
        },
    )?;
    Ok(Listed {
        key: key_of(entry, order).to_owned(),
        document,
    })
}

/// The order of two entries of a list: by name in `collation`, or newest change first; ties
/// broken by `id` (CON-16.4).
fn order_of(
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

/// The page of a list, chosen in one reading of the index: once it holds enough entries, one
/// that comes after them in the order is compared once and left, its texts not read. A person
/// receives a page, however many entries there are (STO-12.5).
struct PageChooser<'a> {
    /// The person.
    viewer: &'a ListViewer<'a>,
    /// What the list keeps.
    filter: &'a ListFilter,
    /// The order.
    order: (ListOrder, &'a Collation),
    /// The page.
    page: ListPage<'a>,
    /// The entries held: at most twice the page, and once `more`, with the last of the page at
    /// its place in the order and those before it in no order.
    held: Vec<FoundEntry>,
    /// Whether an entry was left: there are more than a page.
    more: bool,
}

impl PageChooser<'_> {
    /// How `entry` compares with the place `other` in the order.
    fn compare(&self, entry: &FoundEntry, other: (&str, &str)) -> Ordering {
        let (order, collation) = self.order;
        order_of(order, collation, place_of(entry, order), other)
    }

    /// The last entry of the page as it is held, once there are more.
    fn last(&self) -> Option<&FoundEntry> {
        self.held.get(self.page.limit.checked_sub(1)?)
    }

    /// Leaves every entry held but those of the page, the last of them at its place.
    fn cut(&mut self) {
        let limit = self.page.limit;
        if self.held.len() <= limit {
            return;
        }
        self.more = true;
        if let Some(last) = limit.checked_sub(1) {
            let mut held = std::mem::take(&mut self.held);
            let order = self.order.0;
            held.select_nth_unstable_by(last, |left, right| {
                self.compare(left, place_of(right, order))
            });
            self.held = held;
        }
        self.held.truncate(limit);
    }

    /// The page, each entry whole.
    fn finish(mut self) -> Result<ListedPage, Failure> {
        self.cut();
        let mut held = std::mem::take(&mut self.held);
        let order = self.order.0;
        held.sort_unstable_by(|left, right| self.compare(left, place_of(right, order)));
        let entries = held
            .iter()
            .map(|entry| listed_of(self.viewer, entry, order))
            .collect::<Result<_, _>>()?;
        Ok(ListedPage {
            entries,
            more: self.more,
        })
    }
}

impl Chooser for PageChooser<'_> {
    fn wants(&self, entry: &FoundEntry) -> bool {
        let placed = self.viewer.placed(entry.head());
        let after = self.page.after;
        kept(entry.head(), placed.trash.as_ref(), self.filter)
            && after.is_none_or(|after| self.compare(entry, after).is_gt())
            && (!self.more
                || self
                    .last()
                    .is_some_and(|last| self.compare(entry, place_of(last, self.order.0)).is_lt()))
    }

    fn take(&mut self, entry: FoundEntry) {
        self.held.push(entry);
        if self.held.len() > 2 * self.page.limit {
            self.cut();
        }
    }
}

/// The page `page` of the entries the person may view that `filter` keeps, each whole, in
/// `order` (CON-16.4, CON-64.5): a person never receives what they may not view, nor a count of
/// it.
///
/// # Errors
///
/// `CYX_STO_INDEX_BEHIND` when the index is behind (STO-5.10).
pub fn list_entries(
    (index, freshness): (&LibraryIndex, &dyn Freshness),
    viewer: &ListViewer<'_>,
    filter: &ListFilter,
    (order, collation): (ListOrder, &Collation),
    page: ListPage<'_>,
) -> Result<ListedPage, Failure> {
    let mut chooser = PageChooser {
        viewer,
        filter,
        order: (order, collation),
        page,
        held: Vec::new(),
        more: false,
    };
    index.list_found(freshness, viewer, filter.folder.as_ref(), &mut chooser)?;
    chooser.finish()
}

/// The page `page` of the entries out of the trash bin the person may view whose name,
/// description or tags match the query of `search`, or whose tab names and panel titles do, for a
/// draft only when the person receives it, or that use an item of their catalog that it names; of
/// `kind` when given, in the order `name` (CON-16.15, CON-65.1, CON-65.2). Nothing tells of an
/// item the catalog does not have.
///
/// # Errors
///
/// As [`list_entries`].
pub fn search_entries(
    (index, freshness): (&LibraryIndex, &dyn Freshness),
    viewer: &ListViewer<'_>,
    search: Search<'_>,
    kind: Option<EntryStateKind>,
    collation: &Collation,
    page: ListPage<'_>,
) -> Result<ListedPage, Failure> {
    let filter = ListFilter {
        folder: None,
        kind,
        trash: false,
    };
    let mut chooser = PageChooser {
        viewer,
        filter: &filter,
        order: (ListOrder::Name, collation),
        page,
        held: Vec::new(),
        more: false,
    };
    index.search_found(freshness, viewer, search, &mut chooser)?;
    chooser.finish()
}
