//! The versions and the draft of an entry read by one person, from storage (CON-27.1, CON-62.7):
//! after Delivery, and the same answer for what does not exist and what may not be seen.

use std::sync::Arc;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{EntryVersionDocument, Identity};
use ceyx_delivery::Catalog;
use ceyx_roles::{Action, Actions};
use ceyx_storage::store::ObjectStore;
use ceyx_storage::tree::HeldTree;

use super::VersionPorts;
use super::definition::{Definition, read_definition};
use super::draft::current_draft;
use super::history::{history, version_document, version_named};
use crate::entry::{StoredEntry, read_entry, read_entry_place};
use crate::folder::{FolderReading, Viewer};
use crate::trash::trash_of;

/// An entry a person sees, read from storage.
pub(super) struct Seen {
    /// The entry.
    pub(super) stored: StoredEntry,
    /// The `may` of the person on it (ROL-9).
    pub(super) may: Actions,
    /// Whether it is in the trash bin.
    pub(super) in_trash: bool,
}

/// `CYX_LIB_NOT_FOUND`: the same answer for "does not exist" and "may not be seen" (PRI-8).
pub(super) const fn not_found() -> Failure {
    Failure::new(ErrorCode::LIB_NOT_FOUND)
}

/// The entry `id` as storage holds it, with the `may` of `viewer` there, its place read from storage
/// and `tree` (CON-16.21).
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` when it does not exist or the person may not see it; the failures of the
/// store.
pub(super) async fn seen(
    reading: FolderReading<'_>,
    viewer: &Viewer<'_>,
    tree: &HeldTree,
    id: &Identifier,
) -> Result<Seen, Failure> {
    let stored = read_entry(reading.store, id).await?.ok_or_else(not_found)?;
    let state = &stored.state;
    let trash = trash_of(state.trash.as_ref(), &state.folder, |id| tree.folder(id));
    let place = read_entry_place(reading.store, tree, &state.folder, trash, reading.roles).await?;
    let may = place.may(&viewer.asker, reading.roles);
    if may.is_empty() {
        return Err(not_found());
    }
    Ok(Seen {
        may,
        in_trash: place.trash().is_some(),
        stored,
    })
}

/// The entry `id`, on which `viewer` holds `action`.
///
/// # Errors
///
/// As [`seen`], and `CYX_LIB_NOT_ALLOWED` without `action`, as in the trash bin.
async fn seen_with(
    reading: FolderReading<'_>,
    viewer: &Viewer<'_>,
    id: &Identifier,
    action: Action,
) -> Result<Seen, Failure> {
    let tree = reading.tree().await?;
    let seen = seen(reading, viewer, &tree, id).await?;
    if seen.may.contains(action) {
        Ok(seen)
    } else {
        Err(Failure::new(ErrorCode::LIB_NOT_ALLOWED))
    }
}

/// The published versions of the entry `id`, the newest first, for whoever holds `view`
/// (CON-68.1): each its number, identity, instant, person and note.
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` when the person may not see the entry; `CYX_LIB_NOT_ALLOWED` without `view`;
/// the failures of the store.
pub async fn read_history(
    reading: FolderReading<'_>,
    viewer: &Viewer<'_>,
    id: &Identifier,
) -> Result<Vec<EntryVersionDocument>, Failure> {
    let seen = seen_with(reading, viewer, id, Action::View).await?;
    let versions = history(reading.store, &seen.stored).await?;
    let numbered = versions.into_iter().enumerate().rev();
    numbered
        .map(|(before, published)| version_document(before + 1, published))
        .collect()
}

/// The definition of the version `version` of the history of `seen`.
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` when it is not one of them (CON-62.7); the failures of the store.
pub(super) async fn definition_named(
    store: &dyn ObjectStore,
    seen: &Seen,
    version: &Identity,
) -> Result<Definition, Failure> {
    let content = version_named(store, &seen.stored, version).await?;
    read_definition(
        store,
        seen.stored.state.kind,
        &content.ok_or_else(not_found)?,
    )
    .await
}

/// The version `version` of the history of the entry `id`, for whoever holds `view`, after Delivery
/// with their catalog (`GET /entries/{entry}/versions/{version}`).
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` when the person may not see the entry or the version is not of its history;
/// `CYX_LIB_NOT_ALLOWED` without `view`; the failure of asking for the catalog; the failures of the
/// store.
pub async fn read_version(
    reading: FolderReading<'_>,
    viewer: &Viewer<'_>,
    (id, version): (&Identifier, &Identity),
    ports: VersionPorts<'_>,
) -> Result<Definition, Failure> {
    let seen = seen_with(reading, viewer, id, Action::View).await?;
    let definition = definition_named(reading.store, &seen, version).await?;
    let catalog = ports.catalog_of(viewer.asker.person).await?;
    Ok(definition.delivered(catalog.as_deref()))
}

/// The current draft of the entry `id`, the published version when there is no other, for whoever
/// holds `edit`, after Delivery with their catalog (`GET /entries/{entry}/draft`, STO-6.2).
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` when the person may not see the entry; `CYX_LIB_NOT_ALLOWED` without `edit`;
/// the failure of asking for the catalog; the failures of the store.
pub async fn read_current_draft(
    reading: FolderReading<'_>,
    viewer: &Viewer<'_>,
    id: &Identifier,
    ports: VersionPorts<'_>,
) -> Result<Definition, Failure> {
    let seen = seen_with(reading, viewer, id, Action::Edit).await?;
    let draft = current_draft(reading.store, &seen.stored.state, ports.edits).await?;
    let catalog = ports.catalog_of(viewer.asker.person).await?;
    Ok(draft.definition.delivered(catalog.as_deref()))
}

/// A version to check, whole, and the catalog it is checked with. It never leaves the server: the
/// report made of it passes through Delivery (CON-6.10).
#[derive(Clone, Debug)]
pub struct VersionToCheck {
    /// What the version holds.
    pub definition: Definition,
    /// The catalog of the person, `None` when they have none now.
    pub catalog: Option<Arc<Catalog>>,
}

/// The version `version` of the entry `id`, the current draft or one of its history, for the check
/// of whoever holds `edit` (CON-6.6, CON-62.2).
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` when the person may not see the entry or it has no such version;
/// `CYX_LIB_NOT_ALLOWED` without `edit`; the failure of asking for the catalog; the failures of the
/// store.
pub async fn version_to_check(
    reading: FolderReading<'_>,
    viewer: &Viewer<'_>,
    (id, version): (&Identifier, &Identity),
    ports: VersionPorts<'_>,
) -> Result<VersionToCheck, Failure> {
    let seen = seen_with(reading, viewer, id, Action::Edit).await?;
    let draft = current_draft(reading.store, &seen.stored.state, ports.edits).await?;
    let definition = if draft.identity == *version {
        draft.definition
    } else {
        definition_named(reading.store, &seen, version).await?
    };
    Ok(VersionToCheck {
        definition,
        catalog: ports.catalog_of(viewer.asker.person).await?,
    })
}
