//! The entries of the library: what it knows of each item, by `id`, its name in a folder, the
//! acts made on it, and its lists (CON-16, CON-48).
//!
//! - [`read_entry`], [`entry_body`] and [`entry_sequence`]: the state of an entry in storage,
//!   the sequence `entries/<id>`, read strictly (CON-48.1, CON-48.2, CON-48.5).
//! - [`deliver`] and [`read_entry_for`]: the `ceyx.entry` a person receives, built from that
//!   state (CON-16.10, CON-48.3), the same answer for what does not exist and what may not be
//!   seen (PRI-8, CON-13.4).
//! - [`run_entry_act`] and [`try_move_entry`]: the acts of CON-16.12 that 0.3.0 does, each made
//!   on a state (`on`), checked on storage (CON-16.21), its name claimed (CON-16.14), recorded
//!   first and written as one step of the entry (CON-15.4, STO-3.15).
//! - [`list_entries`] and [`search_entries`]: the lists of `GET /entries` and `POST /search`
//!   from the index, through the filters of the person (CON-16.4, CON-64.5, CON-65).
//! - [`model_state`]: the broken references of an entry for one person (CON-16.16).
//!
//! An entry is in the trash bin by its own `trash`, or with its folder (STO-3.14,
//! [`crate::trash`]). Nothing here logs a name, a description or a tag.

mod act;
mod change;
mod check;
mod claim;
mod document;
mod folders;
mod list;
mod model_state;
mod place;
mod preview;
mod read;
mod request;
mod state;
mod viewer;

pub use act::{EntryOutcome, PanelUses, run_entry_act};
pub use document::{Received, deliver};
pub use list::{ListFilter, ListOrder, ListPage, Listed, ListedPage, list_entries, search_entries};
pub use model_state::model_state;
pub use place::{EntryPlace, LeftFolder, left_of, place_in, read_entry_place};
pub use preview::try_move_entry;
pub use read::read_entry_for;
pub use request::{EntryChange, EntryRequest};
pub use state::{StoredEntry, entry_body, entry_sequence, identity_of, read_entry, state_of_body};
pub use viewer::ListViewer;

pub(crate) use act::{ActMade, record_kind, write_act};
pub(crate) use change::{destination, object, person_in, plain};
pub(crate) use check::Planned;
pub(crate) use claim::EntryHolders;
pub(crate) use document::content_identity;
pub(crate) use folders::{store_personal_folder, touch_personal_folders};
pub(crate) use read::received;
pub(crate) use state::{ENTRY_STATE_VERSION, content_of};

#[cfg(test)]
pub(crate) mod tests;
