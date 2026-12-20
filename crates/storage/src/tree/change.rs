//! An act on the structure of folders as one step of `folders`, refused when it would give two
//! folders of one parent the same name, make a cycle or pass the depth (STO-3.13, CON-17.9).

use std::collections::BTreeMap;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::Date;

use super::body::{PART_LIMITS, part_bytes, tree_body};
use super::folder::{Folder, FolderKind, NameForm, bucket_of};
use super::held::HeldTree;
use crate::act::StepContent;
use crate::removal::{CondemnedContent, save_content};
use crate::sequence::{ContentName, Step, StepHolding};
use crate::store::ObjectStore;

/// A change of the structure of folders (CON-17.10): create, rename, move, delete or reassign,
/// and the day a personal folder was last used (CON-49.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeChange {
    /// A new folder.
    Create(Folder),
    /// A folder that exists, with its new name, parent or kind.
    Update(Folder),
    /// The folder of this `id`, which holds no folder.
    Delete(Identifier),
}

/// A tree changed in memory and checked, ready to be written after `after`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedTree {
    /// The last step of the tree the change was made on.
    pub(super) after: Option<Step>,
    /// The folders after the change.
    pub(super) folders: BTreeMap<String, Folder>,
    /// The parts kept as they were.
    pub(super) kept: BTreeMap<u8, ContentName>,
    /// The parts written again, with their canonical bytes; `None` for a bucket left empty.
    pub(super) written: BTreeMap<u8, Option<Vec<u8>>>,
}

impl ChangedTree {
    /// The last step of the tree the change was made on, the one its step follows.
    #[must_use]
    pub const fn after(&self) -> Option<&Step> {
        self.after.as_ref()
    }
}

/// The level of `folder` in `folders`: 1 at the top. Bounded by the number of folders, since
/// the tree is checked against cycles first.
fn level_of(folders: &BTreeMap<String, Folder>, folder: &Folder) -> usize {
    let mut level = 1;
    let mut current = folder.parent.as_ref();
    while let Some(parent) = current
        && level <= folders.len()
    {
        level += 1;
        current = folders
            .get(parent.as_str())
            .and_then(|at| at.parent.as_ref());
    }
    level
}

/// Whether `ancestor` is `folder` or one of its parents in `folders`.
fn descends_from(folders: &BTreeMap<String, Folder>, folder: &Folder, ancestor: &str) -> bool {
    let mut current = Some(folder);
    let mut steps = 0;
    while let Some(at) = current
        && steps <= folders.len()
    {
        if at.id.as_str() == ancestor {
            return true;
        }
        steps += 1;
        current = at
            .parent
            .as_ref()
            .and_then(|parent| folders.get(parent.as_str()));
    }
    false
}

/// Checks that the parent of `folder` exists, that it is not inside `folder`, that no sibling
/// has its name in the form of `forms`, and that neither it nor a folder inside it passes
/// `levels`.
fn check_placed(
    folders: &BTreeMap<String, Folder>,
    folder: &Folder,
    forms: &dyn NameForm,
    levels: usize,
) -> Result<(), Failure> {
    if let Some(parent) = &folder.parent {
        let parent = folders
            .get(parent.as_str())
            .ok_or_else(|| Failure::new(ErrorCode::LIB_NOT_FOUND))?;
        if descends_from(folders, parent, folder.id.as_str()) {
            return Err(Failure::new(ErrorCode::LIB_FOLDER_CYCLE));
        }
    }
    let form = forms.form(&folder.name);
    let taken = folders.values().any(|other| {
        other.id != folder.id && other.parent == folder.parent && forms.form(&other.name) == form
    });
    if taken {
        return Err(Failure::new(ErrorCode::LIB_NAME_TAKEN));
    }
    let id = folder.id.as_str();
    let too_deep = folders
        .values()
        .any(|other| descends_from(folders, other, id) && level_of(folders, other) > levels);
    if too_deep {
        return Err(Failure::new(ErrorCode::LIB_DEPTH));
    }
    Ok(())
}

/// The folders of `on` after `change`, checked, and the bucket it changes.
fn changed_folders(
    on: &HeldTree,
    change: TreeChange,
    forms: &dyn NameForm,
    levels: usize,
) -> Result<(BTreeMap<String, Folder>, u8), Failure> {
    let mut folders = on.folders.clone();
    let (folder, exists) = match change {
        TreeChange::Create(folder) => (folder, false),
        TreeChange::Update(folder) => (folder, true),
        TreeChange::Delete(id) => {
            if folders.remove(id.as_str()).is_none() {
                return Err(Failure::new(ErrorCode::LIB_NOT_FOUND));
            }
            if folders
                .values()
                .any(|other| other.parent.as_ref() == Some(&id))
            {
                return Err(Failure::internal());
            }
            return Ok((folders, bucket_of(&id)));
        }
    };
    match (folders.contains_key(folder.id.as_str()), exists) {
        (true, false) => return Err(Failure::internal()),
        (false, true) => return Err(Failure::new(ErrorCode::LIB_NOT_FOUND)),
        _ => {}
    }
    let bucket = bucket_of(&folder.id);
    folders.insert(folder.id.as_str().to_owned(), folder.clone());
    check_placed(&folders, &folder, forms, levels)?;
    Ok((folders, bucket))
}

/// Applies `change` to the tree `on` in memory (STO-3.13, CON-17.9): only the part of the
/// folder it changes is written again (CON-49.1). Nothing is written.
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` when the folder changed, or its new parent, is not in the tree;
/// `CYX_LIB_FOLDER_CYCLE` when it would be inside itself; `CYX_LIB_NAME_TAKEN` when a folder of
/// its parent has its name in the form `forms` gives (CNV-4.2); `CYX_LIB_DEPTH` when it, or a
/// folder inside it, would lie deeper than `levels` (CON-17.8, a [Default] of the caller);
/// `CYX_LIB_TOO_MANY` when its part would pass 64 MB (CON-50.4); [`Failure::internal`] when a
/// created `id` exists, a deleted folder holds a folder, or a part would not be written.
pub fn apply(
    on: &HeldTree,
    change: TreeChange,
    forms: &dyn NameForm,
    levels: usize,
) -> Result<ChangedTree, Failure> {
    let (folders, bucket) = changed_folders(on, change, forms, levels)?;
    let mut in_bucket = folders
        .values()
        .filter(|folder| bucket_of(&folder.id) == bucket)
        .peekable();
    let bytes = if in_bucket.peek().is_some() {
        let bytes = part_bytes(bucket, in_bucket)?;
        if u64::try_from(bytes.len()).map_or(true, |length| length > PART_LIMITS.bytes) {
            return Err(Failure::new(ErrorCode::LIB_TOO_MANY));
        }
        Some(bytes)
    } else {
        None
    };
    let mut kept = on.parts.clone();
    kept.remove(&bucket);
    Ok(ChangedTree {
        after: on.last.clone(),
        folders,
        kept,
        written: BTreeMap::from([(bucket, bytes)]),
    })
}

/// The change that records `day` as the day the personal folder `id` was last used
/// (CON-49.4), or `None` when the tree already holds that day or a later one, or the folder is
/// not a personal folder of the tree. Days are of the form `YYYY-MM-DD`, so their order is that
/// of their characters.
#[must_use]
pub fn last_used(on: &HeldTree, id: &Identifier, day: &Date) -> Option<TreeChange> {
    let folder = on.folders.get(id.as_str())?;
    let FolderKind::Personal {
        owner,
        last_used_on,
    } = &folder.kind
    else {
        return None;
    };
    (last_used_on.as_str() < day.as_str()).then(|| {
        TreeChange::Update(Folder {
            kind: FolderKind::Personal {
                owner: owner.clone(),
                last_used_on: day.clone(),
            },
            ..folder.clone()
        })
    })
}

/// Writes the parts of `changed` that changed, each under a name `condemned` does not hold
/// (STO-9.6, STO-3.4), and answers what the step of `folders` holds: the whole tree, its other
/// parts named as they were (CON-49.1).
///
/// # Errors
///
/// The failures of [`save_content`]; [`Failure::internal`] when the body would not be written.
pub async fn write_parts(
    store: &dyn ObjectStore,
    changed: &ChangedTree,
    condemned: &dyn CondemnedContent,
) -> Result<StepContent, Failure> {
    let mut parts = changed.kept.clone();
    for (bucket, bytes) in &changed.written {
        if let Some(bytes) = bytes {
            parts.insert(
                *bucket,
                save_content(store, bytes.clone(), condemned).await?,
            );
        }
    }
    Ok(StepContent {
        holding: StepHolding::State(tree_body(&parts)?),
        claim: None,
    })
}
