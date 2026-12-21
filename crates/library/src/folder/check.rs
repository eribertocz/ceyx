//! An act on the structure of folders checked on the tree it is made on: who may do it, the
//! state it names, and the changes it makes (ROL-9.3, ROL-9.4, ROL-10, CON-17.9, CON-17.10).

use ceyx_contracts::document::{Identifier, Node};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::Date;
use ceyx_roles::{Action, Actions, FolderAct, Item, Parent, may_act};
use ceyx_storage::tree::{
    Folder, FolderKind, HeldTree, TrashTime, TreeChange, last_used, trash_changes,
};

use super::document::folder_identity;
use super::id::personal_folder_id_in;
use super::personal::{new_personal_folder, personal_folder_name};
use super::place::{chain_of, read_place};
use super::read::{FolderReading, Viewer};
use super::recover::{recover, trashed_may};
use super::request::{NewOwner, TreeRequest};

/// What a checked act writes and records.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Checked {
    /// The changes of its one step of the tree, in order (STO-3.13).
    pub(super) changes: Vec<TreeChange>,
    /// What it changed, as CON-15.16 gives it.
    pub(super) before: Option<Node>,
    /// The same, after.
    pub(super) after: Option<Node>,
}

/// What the act needs besides the tree: who asks, the `id` a created folder takes and the day
/// of the act (CON-49.4).
#[derive(Clone, Copy)]
pub(super) struct ActInput<'a> {
    /// How folders are read.
    pub(super) reading: FolderReading<'a>,
    /// Who asks.
    pub(super) viewer: &'a Viewer<'a>,
    /// The `id` of the folder `create_folder` makes.
    pub(super) new_id: &'a Identifier,
    /// The UTC day of the act.
    pub(super) day: &'a Date,
    /// When a folder the act sends to the trash bin goes there and is removed (CON-66.1).
    pub(super) time: &'a TrashTime,
}

/// `code` as a failure.
pub(super) const fn refused(code: ErrorCode) -> Failure {
    Failure::new(code)
}

/// An object of one member.
pub(super) fn object(members: Vec<(&str, Node)>) -> Node {
    Node::Object(
        members
            .into_iter()
            .map(|(name, node)| (name.to_owned(), node))
            .collect(),
    )
}

/// `parent` as members of a record: none at the top.
pub(super) fn parent_members(parent: Option<&Identifier>) -> Vec<(&'static str, Node)> {
    parent
        .map(|parent| ("parent", Node::Text(parent.as_str().to_owned())))
        .into_iter()
        .collect()
}

/// The session's `may` on the folder `id` of `tree`.
pub(super) async fn may_on(
    input: &ActInput<'_>,
    tree: &HeldTree,
    id: &Identifier,
) -> Result<Actions, Failure> {
    let place = read_place(input.reading.store, tree, id).await?;
    Ok(place.may(&input.viewer.asker, Item::Folder, input.reading.roles))
}

/// The folder an act places a folder in, with the session's `may` on it, and the change that
/// stores the person's own personal folder when it is not stored yet (ROL-10.1).
async fn target(
    input: &ActInput<'_>,
    tree: &HeldTree,
    parent: Option<&Identifier>,
) -> Result<(Option<Actions>, Option<TreeChange>), Failure> {
    let Some(parent) = parent else {
        return Ok((None, None));
    };
    if tree.folder(parent).is_some() {
        let may = may_on(input, tree, parent).await?;
        if may.is_empty() {
            return Err(refused(ErrorCode::LIB_NOT_FOUND));
        }
        return Ok((Some(may), None));
    }
    let owner = input.viewer.owner();
    if *parent != personal_folder_id_in(tree, &owner)?
        || !input.viewer.asker.may_ever(Action::PersonalFolder)
    {
        return Err(refused(ErrorCode::LIB_NOT_FOUND));
    }
    let name = personal_folder_name(input.viewer.name, &owner);
    let stored = new_personal_folder(parent.clone(), &owner, name, input.day.clone());
    let may = ceyx_roles::may(
        &input.viewer.asker,
        Item::Folder,
        ceyx_roles::Place::Personal(input.viewer.asker.person),
    );
    Ok((Some(may), Some(TreeChange::Create(stored))))
}

/// The folder `id` an act is made on, checked: seen by the session, in the state `on`, and out
/// of the trash bin. A folder in the trash bin answers `CYX_LIB_WRONG_STATE` to whoever may
/// recover it, and is not found by anyone else (CON-66.2).
async fn acted<'a>(
    input: &ActInput<'_>,
    tree: &'a HeldTree,
    id: &Identifier,
    on: &ceyx_contracts::generated::Identity,
) -> Result<(&'a Folder, Actions), Failure> {
    let folder = tree
        .folder(id)
        .ok_or_else(|| refused(ErrorCode::LIB_NOT_FOUND))?;
    if folder.in_trash() {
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
        return Err(refused(ErrorCode::LIB_WRONG_STATE));
    }
    let place = read_place(input.reading.store, tree, id).await?;
    let may = place.may(&input.viewer.asker, Item::Folder, input.reading.roles);
    if may.is_empty() {
        return Err(refused(ErrorCode::LIB_NOT_FOUND));
    }
    if folder_identity(folder, place.own_grants())? != *on {
        return Err(refused(ErrorCode::LIB_STATE_CHANGED));
    }
    Ok((folder, may))
}

/// The parent of `folder` as Roles takes it, with the session's `may` on it.
async fn parent_of(
    input: &ActInput<'_>,
    tree: &HeldTree,
    folder: &Folder,
) -> Result<Option<Actions>, Failure> {
    match &folder.parent {
        None => Ok(None),
        Some(parent) => Ok(Some(may_on(input, tree, parent).await?)),
    }
}

/// `may` as the parent Roles takes.
fn as_parent(may: Option<&Actions>) -> Parent<'_> {
    may.map_or(Parent::Top, Parent::Folder)
}

/// Refuses an act the session may not do (CON-17.10).
pub(super) fn allowed(input: &ActInput<'_>, act: FolderAct<'_>) -> Result<(), Failure> {
    if may_act(&input.viewer.asker, act) {
        Ok(())
    } else {
        Err(refused(ErrorCode::LIB_NOT_ALLOWED))
    }
}

/// The changes that record the day of the act in each personal folder that holds a folder
/// it changes, and that is not changed by the act itself (CON-49.4).
pub(super) fn touched(
    tree: &HeldTree,
    places: &[Option<&Identifier>],
    day: &Date,
) -> Vec<TreeChange> {
    let mut roots: Vec<Identifier> = places
        .iter()
        .flatten()
        .filter_map(|id| chain_of(tree, id).ok()?.last().map(|root| root.id.clone()))
        .collect();
    roots.sort_by(|left, right| left.as_str().cmp(right.as_str()));
    roots.dedup();
    roots
        .iter()
        .filter_map(|root| last_used(tree, root, day))
        .collect()
}

/// Checks `request` on `tree` for the session of `input` and answers its changes (ROL-9.3,
/// ROL-9.4, ROL-10.1, ROL-10.5, CON-17.10).
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` when a folder it names does not exist or may not be seen;
/// `CYX_LIB_STATE_CHANGED` when the folder is not in the state `on`; `CYX_LIB_NOT_ALLOWED`
/// when the session may not do it; the failures of the store.
pub(super) async fn check(
    input: &ActInput<'_>,
    tree: &HeldTree,
    request: &TreeRequest,
) -> Result<Checked, Failure> {
    match request {
        TreeRequest::Create { parent, name } => create(input, tree, parent.as_ref(), name).await,
        TreeRequest::Rename { folder, on, name } => {
            let (folder, _) = acted(input, tree, folder, on).await?;
            let parent = shared_parent(input, tree, folder).await?;
            allowed(
                input,
                FolderAct::Rename {
                    parent: as_parent(parent.as_ref()),
                },
            )?;
            let mut changes = vec![TreeChange::Update(Folder {
                name: name.clone(),
                ..folder.clone()
            })];
            changes.extend(touched(tree, &[Some(&folder.id)], input.day));
            Ok(Checked {
                changes,
                before: Some(object(vec![("name", Node::Text(folder.name.clone()))])),
                after: Some(object(vec![("name", Node::Text(name.clone()))])),
            })
        }
        TreeRequest::Move { folder, on, parent } => {
            move_folder(input, tree, folder, on, parent.as_ref()).await
        }
        TreeRequest::Delete { folder, on } => {
            let (folder, _) = acted(input, tree, folder, on).await?;
            let parent = shared_parent(input, tree, folder).await?;
            allowed(
                input,
                FolderAct::Delete {
                    parent: as_parent(parent.as_ref()),
                },
            )?;
            let mut changes = trash_changes(tree, &folder.id, input.time)?;
            changes.extend(touched(tree, &[folder.parent.as_ref()], input.day));
            let mut before = parent_members(folder.parent.as_ref());
            before.push(("name", Node::Text(folder.name.clone())));
            Ok(Checked {
                changes,
                before: Some(object(before)),
                after: None,
            })
        }
        TreeRequest::Recover { folder, on } => recover(input, tree, folder, on).await,
        TreeRequest::Reassign { folder, on, to } => reassign(input, tree, folder, on, to).await,
    }
}

/// The parent of a shared folder; a personal folder is changed only as ROL-10 says (ROL-9.4).
async fn shared_parent(
    input: &ActInput<'_>,
    tree: &HeldTree,
    folder: &Folder,
) -> Result<Option<Actions>, Failure> {
    if folder.kind != FolderKind::Shared {
        return Err(refused(ErrorCode::LIB_NOT_ALLOWED));
    }
    parent_of(input, tree, folder).await
}

/// `create_folder` of `name` in `parent`.
async fn create(
    input: &ActInput<'_>,
    tree: &HeldTree,
    parent: Option<&Identifier>,
    name: &str,
) -> Result<Checked, Failure> {
    let (may, stored) = target(input, tree, parent).await?;
    allowed(
        input,
        FolderAct::Create {
            parent: as_parent(may.as_ref()),
        },
    )?;
    let created = Folder {
        id: input.new_id.clone(),
        name: name.to_owned(),
        parent: parent.cloned(),
        kind: FolderKind::Shared,
        trash: None,
    };
    let mut changes: Vec<TreeChange> = stored.into_iter().collect();
    changes.push(TreeChange::Create(created));
    changes.extend(touched(tree, &[parent], input.day));
    let mut after = parent_members(parent);
    after.push(("name", Node::Text(name.to_owned())));
    Ok(Checked {
        changes,
        before: None,
        after: Some(object(after)),
    })
}

/// `move_folder` of `folder` into `parent`.
async fn move_folder(
    input: &ActInput<'_>,
    tree: &HeldTree,
    folder: &Identifier,
    on: &ceyx_contracts::generated::Identity,
    parent: Option<&Identifier>,
) -> Result<Checked, Failure> {
    let (folder, _) = acted(input, tree, folder, on).await?;
    let old = shared_parent(input, tree, folder).await?;
    let (new, stored) = target(input, tree, parent).await?;
    allowed(
        input,
        FolderAct::Move {
            parent: as_parent(old.as_ref()),
            new_parent: as_parent(new.as_ref()),
        },
    )?;
    let mut changes: Vec<TreeChange> = stored.into_iter().collect();
    changes.push(TreeChange::Update(Folder {
        parent: parent.cloned(),
        ..folder.clone()
    }));
    changes.extend(touched(tree, &[folder.parent.as_ref(), parent], input.day));
    Ok(Checked {
        changes,
        before: Some(object(parent_members(folder.parent.as_ref()))),
        after: Some(object(parent_members(parent))),
    })
}

/// `reassign_personal_folder` of `folder` to `to` (ROL-10.5): what it holds moves, as one
/// folder named after the old owner, into the personal folder of `to`, stored by the act when
/// it is not.
async fn reassign(
    input: &ActInput<'_>,
    tree: &HeldTree,
    folder: &Identifier,
    on: &ceyx_contracts::generated::Identity,
    to: &NewOwner,
) -> Result<Checked, Failure> {
    let (folder, may) = acted(input, tree, folder, on).await?;
    let FolderKind::Personal { owner, .. } = &folder.kind else {
        return Err(refused(ErrorCode::LIB_NOT_ALLOWED));
    };
    let new_id = personal_folder_id_in(tree, &to.owner)?;
    if !may.contains(Action::LibraryAdmin)
        || !Action::PersonalFolder.allowed_to(to.role)
        || new_id == folder.id
    {
        return Err(refused(ErrorCode::LIB_NOT_ALLOWED));
    }
    let mut changes = Vec::new();
    if tree.folder(&new_id).is_none() {
        let name = personal_folder_name(to.name.as_deref(), &to.owner);
        let stored = new_personal_folder(new_id.clone(), &to.owner, name, input.day.clone());
        changes.push(TreeChange::Create(stored));
    } else {
        changes.extend(last_used(tree, &new_id, input.day));
    }
    changes.push(TreeChange::Update(Folder {
        parent: Some(new_id),
        kind: FolderKind::Shared,
        ..folder.clone()
    }));
    let person = |owner: &ceyx_storage::tree::FolderOwner| {
        object(vec![(
            "owner",
            object(vec![
                ("issuer", Node::Text(owner.issuer.clone())),
                ("subject", Node::Text(owner.subject.clone())),
            ]),
        )])
    };
    Ok(Checked {
        changes,
        before: Some(person(owner)),
        after: Some(person(&to.owner)),
    })
}
