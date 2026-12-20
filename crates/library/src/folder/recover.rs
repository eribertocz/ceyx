//! A folder in the trash bin: who may recover it, and `recover_folder` checked on the tree
//! (CON-66.2, CON-66.3, ROL-9.3, ROL-10.6).

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::Identity;
use ceyx_roles::{Action, Actions, FolderAct, Item, Parent, Role};
use ceyx_storage::tree::{
    Folder, FolderKind, HeldTree, RecoveredInto, TreeChange, last_used, recover_changes,
};

use super::check::{ActInput, Checked, allowed, may_on, refused, touched};
use super::document::folder_identity;
use super::id::personal_folder_id_in;
use super::personal::{new_personal_folder, personal_folder_name};
use super::place::read_place;
use super::read::{FolderReading, Viewer};

/// The `may` of the folder `folder` of `tree`, which is in the trash bin: `folders`, the action
/// `recover_folder` needs, for whoever holds it on the folder it left, or an administrator when
/// it left the top level; for the personal folder of a forgotten owner, an administrator only
/// (ROL-9.3, ROL-9.4, ROL-10.6). A folder sent there with another one is seen by nobody
/// (CON-66.2). Empty: not seen.
///
/// # Errors
///
/// The failures of the store.
pub(super) async fn trashed_may(
    reading: FolderReading<'_>,
    viewer: &Viewer<'_>,
    tree: &HeldTree,
    folder: &Folder,
) -> Result<Actions, Failure> {
    let Some(trash) = &folder.trash else {
        return Ok(Actions::default());
    };
    let asker = &viewer.asker;
    let administrator = asker.role() == Role::Administrator && asker.may_ever(Action::Folders);
    let holds = match (&trash.with, &folder.kind, &trash.from) {
        (Some(_), _, _) => false,
        (None, FolderKind::Personal { .. }, _) | (None, FolderKind::Shared, None) => administrator,
        (None, FolderKind::Shared, Some(from)) => match tree.folder(from) {
            Some(left) if !left.in_trash() => read_place(reading.store, tree, from)
                .await?
                .may(asker, Item::Folder, reading.roles)
                .contains(Action::Folders),
            _ => administrator,
        },
    };
    Ok(if holds {
        Actions::of([Action::Folders])
    } else {
        Actions::default()
    })
}

/// `recover_folder` of the folder deleted `id`, made on `on` (CON-66.3): it returns into its
/// `trash.from`, or to the top when it has none, with every folder sent with it. The personal
/// folder of a forgotten owner returns, as one shared folder, into the personal folder of the
/// administrator who recovers it, stored by the act when it is not (ROL-10.6, ROL-10.1).
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` when the folder is not a folder deleted in the trash bin that the session
/// may recover; `CYX_LIB_STATE_CHANGED` when it is not in the state `on`; `CYX_LIB_NOT_ALLOWED`
/// when the session may not place it where it returns; the failures of the store.
pub(super) async fn recover(
    input: &ActInput<'_>,
    tree: &HeldTree,
    id: &Identifier,
    on: &Identity,
) -> Result<Checked, Failure> {
    let folder = tree
        .folder(id)
        .filter(|folder| {
            folder
                .trash
                .as_ref()
                .is_some_and(|trash| trash.with.is_none())
        })
        .ok_or_else(|| refused(ErrorCode::LIB_NOT_FOUND))?;
    if trashed_may(input.reading, input.viewer, tree, folder)
        .await?
        .is_empty()
    {
        return Err(refused(ErrorCode::LIB_NOT_FOUND));
    }
    let place = read_place(input.reading.store, tree, id).await?;
    if folder_identity(folder, place.own_grants())? != *on {
        return Err(refused(ErrorCode::LIB_STATE_CHANGED));
    }
    let from: Option<Identifier> = folder.trash.as_ref().and_then(|trash| trash.from.clone());
    let mut changes = Vec::new();
    let into = if matches!(folder.kind, FolderKind::Personal { .. }) {
        into_own_personal(input, tree, &mut changes)?
    } else {
        let parent = match &from {
            Some(from) => Some(may_on(input, tree, from).await?),
            None => None,
        };
        allowed(
            input,
            FolderAct::Create {
                parent: parent.as_ref().map_or(Parent::Top, Parent::Folder),
            },
        )?;
        changes.extend(touched(tree, &[from.as_ref()], input.day));
        RecoveredInto::Before
    };
    changes.extend(recover_changes(tree, id, &into)?);
    Ok(Checked {
        changes,
        before: None,
        after: None,
    })
}

/// Where the personal folder of a forgotten owner returns: into the personal folder of the
/// administrator who recovers it, whose storing or day of last use `changes` receives
/// (ROL-10.6, ROL-10.1, CON-49.4).
///
/// # Errors
///
/// [`Failure::internal`] when no `id` is free for that personal folder.
fn into_own_personal(
    input: &ActInput<'_>,
    tree: &HeldTree,
    changes: &mut Vec<TreeChange>,
) -> Result<RecoveredInto, Failure> {
    let owner = input.viewer.owner();
    let own = personal_folder_id_in(tree, &owner)?;
    if tree.folder(&own).is_none() {
        let name = personal_folder_name(input.viewer.name, &owner);
        changes.push(TreeChange::Create(new_personal_folder(
            own.clone(),
            &owner,
            name,
            input.day.clone(),
        )));
    } else {
        changes.extend(last_used(tree, &own, input.day));
    }
    Ok(RecoveredInto::Folder(own))
}
