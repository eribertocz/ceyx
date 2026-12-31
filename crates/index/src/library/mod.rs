//! The library in the index: entries, folders and grants from the feeds, and the texts for
//! search (STO-5.2, STO-5.4, STO-5.12).
//!
//! [`LibraryIndex`] holds every sequence of `entries/…` and `grants/…`, and `folders`, with
//! the last step it knows and the body of its state ([`IndexedState`], CON-54.3), and from them
//! per entry an [`IndexedEntry`] and the folder tree with each folder's grants
//! ([`FolderView`]). It follows the feeds as a [`crate::follow::FeedSink`]; a server that
//! starts with no snapshot builds it from storage ([`LibraryIndex::rebuild`], STO-5.16).
//!
//! It answers only what STO-5.4 lets the index answer: lists, search, "used in" and whether a
//! person may open a published version, through the [`Viewer`] who asks (CON-16.4,
//! CON-16.15), and `CYX_STO_INDEX_BEHIND` when its follower is behind ([`Freshness`],
//! STO-5.10). The texts are compared in the search form the Text door gives (CNV-4.1), found by
//! their trigrams ([`SearchQuery`]).
//!
//! While a feed cannot be followed, the folder tree and the grants that decide come from storage
//! ([`StoredAccess`], STO-5.17).
//!
//! Nothing here logs a step, a body or a text.

mod answers;
mod aside;
mod body;
mod catalog_items;
mod entries;
mod entry;
mod folders;
mod held_by;
mod index;
mod packed;
mod packing;
mod postings;
mod read_out;
mod rebuild;
mod same_access;
mod search;
mod sequences;
mod stored_access;
mod taken;

pub use answers::{Chooser, Freshness, PublishedAnswer, SEARCH_PAGE, Search, SearchPage, Viewer};
pub(crate) use aside::aside;
pub use body::StoredBody;
pub(crate) use body::{BODY_VERSION, corrupt, read_strict};
pub use catalog_items::CatalogItems;
pub(crate) use entry::content_name_of;
pub use entry::{EntryHead, EntryState, FoundEntry, IndexedEntry};
pub use folders::{FolderView, TextNameForm};
pub use index::LibraryIndex;
pub use search::{SearchQuery, TextPlace};
pub use sequences::{AnsweredState, IndexedState};
pub use stored_access::StoredAccess;

#[cfg(test)]
pub(crate) mod tests;
