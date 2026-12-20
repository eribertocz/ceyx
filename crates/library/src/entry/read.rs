//! An entry read by one person, from storage: what they receive of it, or not found
//! (CON-16.4, CON-16.8, CON-13.4).

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::EntryDocument;
use ceyx_storage::tree::{HeldTree, read_tree};

use super::act::PanelUses;
use super::document::{Received, deliver};
use super::place::read_entry_place;
use super::state::{StoredEntry, read_entry};
use crate::folder::{FolderReading, Viewer};
use crate::trash::trash_of;

/// The entry `stored` as `viewer` receives it, its place read from storage and `tree`.
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` when the person may not see it; the failures of the store and of
/// `uses`.
pub(super) async fn received(
    reading: FolderReading<'_>,
    viewer: &Viewer<'_>,
    tree: &HeldTree,
    stored: &StoredEntry,
    uses: &dyn PanelUses,
) -> Result<EntryDocument, Failure> {
    let state = &stored.state;
    let trash = trash_of(state.trash.as_ref(), &state.folder, |id| tree.folder(id));
    let place = read_entry_place(reading.store, tree, &state.folder, trash, reading.roles).await?;
    let may = place.may(&viewer.asker, reading.roles);
    if may.is_empty() {
        return Err(Failure::new(ErrorCode::LIB_NOT_FOUND));
    }
    let used_in = if state.kind.as_str() == "library_panel" {
        Some(uses.used_in(&state.id)?.len())
    } else {
        None
    };
    deliver(
        state,
        &Received {
            identity: &stored.identity,
            may: &may,
            trash: place.trash(),
            used_in,
        },
    )
}

/// The entry `id` as `viewer` receives it, read from storage (`GET /entries/{entry}`): the
/// same answer for what does not exist and what may not be seen, an entry in the trash bin
/// included for a reader (PRI-8, CON-16.8, CON-13.4).
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` as above; the failures of the store and of `uses`.
pub async fn read_entry_for(
    reading: FolderReading<'_>,
    viewer: &Viewer<'_>,
    id: &Identifier,
    uses: &dyn PanelUses,
) -> Result<EntryDocument, Failure> {
    let tree = read_tree(reading.store, reading.forms).await?;
    let stored = read_entry(reading.store, id)
        .await?
        .ok_or_else(|| Failure::new(ErrorCode::LIB_NOT_FOUND))?;
    received(reading, viewer, &tree, &stored, uses).await
}
