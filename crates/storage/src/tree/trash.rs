//! A folder sent to the trash bin with every folder under it, and recovered as one (CON-66.1,
//! CON-66.3, CON-17.7, STO-3.14).
//!
//! A folder in the trash bin is at the top of the tree, with its parent before in `trash.from`;
//! each folder under the folder deleted also holds `trash.with`, the `id` of that folder. What
//! the folders hold goes with them: the tree decides that an item of a folder in the trash bin
//! is in the trash bin (STO-3.14), so the act is one step of `folders`.

use std::collections::BTreeMap;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::Instant;

use super::change::TreeChange;
use super::folder::{Folder, FolderKind, FolderOwner, FolderTrash};
use super::held::HeldTree;

/// When an item goes to the trash bin, when it is removed, and who sends it there (CON-66.1,
/// ROL-9.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrashTime {
    /// `trash.since`: the instant of the act.
    pub since: Instant,
    /// `trash.until`: `since` plus `keep.trash` (CFG-6.2).
    pub until: Instant,
    /// `trash.by`: the person who deletes, stored only.
    pub by: FolderOwner,
}

/// The folders under `id` in `on`, out of the trash bin, each after its parent.
fn under<'a>(on: &'a HeldTree, id: &Identifier) -> Vec<&'a Folder> {
    let mut children: BTreeMap<&str, Vec<&Folder>> = BTreeMap::new();
    for folder in on.folders() {
        if let Some(parent) = &folder.parent
            && !folder.in_trash()
        {
            children.entry(parent.as_str()).or_default().push(folder);
        }
    }
    let mut found = Vec::new();
    let mut next = vec![id.as_str()];
    while let Some(parent) = next.pop() {
        for child in children.get(parent).into_iter().flatten() {
            if found.len() >= on.folders.len() {
                return found;
            }
            found.push(*child);
            next.push(child.id.as_str());
        }
    }
    found
}

/// The changes that send the folder `id` of `on`, and every folder under it, to the trash bin
/// at `time`, as one step (CON-66.1): each at the top, `trash.from` its parent before, and for
/// each folder under it `trash.with` the `id` of `id`.
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` when `on` has no folder `id` out of the trash bin.
pub fn trash_changes(
    on: &HeldTree,
    id: &Identifier,
    time: &TrashTime,
) -> Result<Vec<TreeChange>, Failure> {
    let folder = on
        .folder(id)
        .filter(|folder| !folder.in_trash())
        .ok_or_else(|| Failure::new(ErrorCode::LIB_NOT_FOUND))?;
    let trashed = |folder: &Folder, with: Option<&Identifier>| {
        TreeChange::Update(Folder {
            parent: None,
            trash: Some(FolderTrash {
                since: time.since.clone(),
                until: time.until.clone(),
                from: folder.parent.clone(),
                with: with.cloned(),
                by: time.by.clone(),
            }),
            ..folder.clone()
        })
    };
    let mut changes = vec![trashed(folder, None)];
    changes.extend(
        under(on, id)
            .into_iter()
            .map(|inner| trashed(inner, Some(id))),
    );
    Ok(changes)
}

/// The parent the folder deleted `folder` of `on` returns into when it is recovered (CON-66.3):
/// its `trash.from`, or the top when it has none or when that folder is itself in the trash bin.
#[must_use]
pub fn returns_into(on: &HeldTree, folder: &Folder) -> Option<Identifier> {
    folder
        .trash
        .as_ref()
        .and_then(|trash| trash.from.clone())
        .filter(|from| !on.folder(from).is_some_and(Folder::in_trash))
}

/// Where a folder recovered from the trash bin goes (CON-66.3, ROL-10.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecoveredInto {
    /// Into its `trash.from`, or to the top when it has none or when that folder is in the
    /// trash bin.
    Before,
    /// Into this folder, as a shared folder: the personal folder of a forgotten owner,
    /// recovered into the personal folder of an administrator (ROL-10.6).
    Folder(Identifier),
}

/// The changes that bring the folder deleted `id` back out of the trash bin, into `into`, with
/// every folder whose `trash.with` names it, each into its own `trash.from`, as one step
/// (CON-66.3). Each folder comes after its parent, so names and depth are checked as each one
/// is placed.
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` when `on` has no folder `id` in the trash bin, or when it was sent there
/// with another folder (CON-66.2).
pub fn recover_changes(
    on: &HeldTree,
    id: &Identifier,
    into: &RecoveredInto,
) -> Result<Vec<TreeChange>, Failure> {
    let folder = on
        .folder(id)
        .filter(|folder| {
            folder
                .trash
                .as_ref()
                .is_some_and(|trash| trash.with.is_none())
        })
        .ok_or_else(|| Failure::new(ErrorCode::LIB_NOT_FOUND))?;
    let root = match into {
        RecoveredInto::Before => Folder {
            parent: returns_into(on, folder),
            trash: None,
            ..folder.clone()
        },
        RecoveredInto::Folder(parent) => Folder {
            parent: Some(parent.clone()),
            kind: FolderKind::Shared,
            trash: None,
            ..folder.clone()
        },
    };
    let inner: Vec<Folder> = on
        .folders()
        .filter(|other| {
            other
                .trash
                .as_ref()
                .is_some_and(|trash| trash.with.as_ref() == Some(id))
        })
        .map(|other| Folder {
            parent: other.trash.as_ref().and_then(|trash| trash.from.clone()),
            trash: None,
            ..other.clone()
        })
        .collect();
    let mut changes = vec![TreeChange::Update(root.clone())];
    changes.extend(parents_first(&root.id, inner)?);
    Ok(changes)
}

/// The changes that place `inner` after `root`, each folder after its parent.
///
/// # Errors
///
/// [`Failure::internal`] when a folder of `inner` has a parent that is neither `root` nor
/// another of them, which the tree excludes.
fn parents_first(root: &Identifier, mut inner: Vec<Folder>) -> Result<Vec<TreeChange>, Failure> {
    let mut placed = vec![root.clone()];
    let mut changes = Vec::with_capacity(inner.len());
    while !inner.is_empty() {
        let before = inner.len();
        let (ready, waiting): (Vec<Folder>, Vec<Folder>) = inner.into_iter().partition(|other| {
            other
                .parent
                .as_ref()
                .is_some_and(|parent| placed.contains(parent))
        });
        for folder in ready {
            placed.push(folder.id.clone());
            changes.push(TreeChange::Update(folder));
        }
        if waiting.len() == before {
            return Err(Failure::internal());
        }
        inner = waiting;
    }
    Ok(changes)
}
