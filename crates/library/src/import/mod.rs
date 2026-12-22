//! `import`: a dashboard file read, checked whole and created as a draft, or refused with
//! nothing written (EXP-7.2 to EXP-7.10, CON-16.11, CON-16.13).
//!
//! The file is untrusted: [`run_import`] reads it under the limits of EXP-7.4, checks its
//! documents against their contracts and their own references (EXP-7.10), decodes and writes
//! again its images one at a time, replaces each link to a library panel by a copy (EXP-7.7),
//! and only then claims the name, records the act and creates the entry, its first version
//! the dashboard with a new `id` (EXP-7.3). Its texts stay text: nothing of them is read as
//! markup (PRI-16). At most one import per person and the configured number per server run at
//! once ([`ImportSlots`], EXP-7.5). Nothing of the model is checked in 0.3.0.

mod act;
mod check;
mod file;
mod name;
mod refusal;
mod search;
mod slots;

use std::sync::Arc;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::EntryDocument;
use ceyx_roles::Action;
use ceyx_storage::tree::read_tree;

use act::{NewEntry, create_entry, new_entry_id};
use check::{checked_draft, dashboard_bytes};
use file::members_of;
pub use refusal::ImportFailure;
pub use slots::{ImportSlot, ImportSlots};

use crate::entry::{
    PanelUses, destination, read_entry, received, store_personal_folder, touch_personal_folders,
};
use crate::folder::{FolderActs, Requester, day_of, personal_folder_id_in, read_tree_again};
use crate::trash::instant_of;

/// The most bytes of the first version of a draft (CON-2.24).
const MOST_DASHBOARD_BYTES: usize = 2_000_000;

/// An import as the caller asks it: the file and the folder named, if any (EXP-7.8, EXP-7.9).
#[derive(Clone, Copy, Debug)]
pub struct ImportRequest<'a> {
    /// The bytes of the file, at most 20 MB (EXP-7.8).
    pub file: &'a [u8],
    /// The folder the draft goes in; without one, the person's personal folder.
    pub folder: Option<&'a Identifier>,
}

/// Runs `request` for `requester` (EXP-7.2): a slot taken (EXP-7.5); the folder checked, where
/// the person needs `create`, or their personal folder (EXP-7.9); the whole file checked; then
/// the personal folder stored when the draft is its first item (ROL-10.1), the name claimed,
/// the act recorded and the entry created. It answers the `ceyx.entry` of the draft, whose
/// `draft.identity` is the `base` of its first edit (CON-16.13).
///
/// # Errors
///
/// `CYX_EXP_IMPORT_BUSY`; `CYX_LIB_NOT_FOUND` and `CYX_LIB_NOT_ALLOWED` for the folder;
/// `CYX_EXP_IMPORT_TOO_LARGE` and `CYX_EXP_IMPORT_INVALID`, the second at its place in the
/// file (EXP-7.10); the failures of [`create_entry`]. A refused import leaves no claim, no
/// record and no step.
pub async fn run_import(
    acts: FolderActs<'_>,
    requester: &Requester<'_>,
    slots: &ImportSlots,
    request: ImportRequest<'_>,
    uses: &dyn PanelUses,
) -> Result<EntryDocument, ImportFailure> {
    let viewer = &requester.viewer;
    let _slot = slots.take(viewer.asker.person)?;
    let wall = acts.writer.clock.wall_time();
    let (now, day) = (instant_of(wall)?, day_of(wall)?);
    let store = acts.reading.store;
    let tree = Arc::new(read_tree(store, acts.reading.forms).await?);
    let folder = match request.folder {
        Some(folder) => folder.clone(),
        None => personal_folder_id_in(&tree, &viewer.owner())?,
    };
    let reached = destination(acts.reading, viewer, &day, &tree, &folder)
        .await
        .map_err(|failure| match request.folder {
            Some(_) => failure,
            None => Failure::new(ErrorCode::LIB_NOT_ALLOWED),
        })?;
    if !reached.may.contains(Action::Create) {
        return Err(Failure::new(ErrorCode::LIB_NOT_ALLOWED).into());
    }
    let (mut dashboard, images) = checked_draft(&members_of(request.file)?)?;
    let id = new_entry_id(&acts)?;
    dashboard.id = id.clone();
    let bytes = dashboard_bytes(&dashboard);
    if bytes.len() > MOST_DASHBOARD_BYTES {
        return Err(refusal::too_large());
    }
    if let Some(stored) = &reached.stored {
        store_personal_folder(&acts, &tree, stored).await?;
    }
    let entry = NewEntry {
        id: &id,
        dashboard: &dashboard,
        bytes: &bytes,
        images: &images,
        folder: &folder,
        now: &now,
    };
    create_entry(&acts, requester, &entry).await?;
    touch_personal_folders(&acts, &tree, std::slice::from_ref(&folder), &day).await;
    let stored = read_entry(store, &id)
        .await?
        .ok_or_else(|| Failure::new(ErrorCode::LIB_NOT_FOUND))?;
    let tree = read_tree_again(acts.reading, &tree).await?;
    Ok(received(acts.reading, viewer, &tree, &stored, uses).await?)
}

#[cfg(test)]
mod tests;
