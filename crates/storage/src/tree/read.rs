//! Reading the folder tree and checking it whole (STO-3.13, CON-50.4).

use std::collections::{BTreeMap, BTreeSet};

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;

use super::body::{PART_LIMITS, part_folders, parts_of};
use super::folder::{Folder, FolderKind, NameForm, bucket_of};
use super::held::HeldTree;
use super::several::{ReadFuture, Several};
use crate::claim::FoldedName;
use crate::sequence::{SequenceName, end_of, read_content, state_of};
use crate::store::{ObjectStore, ReadOutcome, corrupt};

/// The name of the sequence of the folder tree (STO-2.3).
pub(super) const FOLDERS: &str = "folders";

/// The sequence `folders`.
pub(super) fn folders_sequence() -> Result<SequenceName, Failure> {
    SequenceName::new(FOLDERS)
}

/// Why a set of folders is not a tree (CON-50.4, STO-3.13).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fault {
    /// A `parent` names no folder.
    MissingParent,
    /// The parents form a cycle.
    Cycle,
    /// Two shared folders of one parent have the same name (CNV-4.2).
    SameName,
}

/// The first fault of `folders`, or `None` when they form a tree. Names are compared among the
/// shared folders of a parent only (CON-50.4), out of the trash bin: a folder in it holds no
/// name, so a sibling may take its name before it is recovered (CON-66.3).
pub(super) fn fault_of(folders: &BTreeMap<String, Folder>, forms: &dyn NameForm) -> Option<Fault> {
    let mut names: BTreeSet<(Option<&str>, FoldedName)> = BTreeSet::new();
    for folder in folders.values() {
        let parent = folder.parent.as_ref().map(Identifier::as_str);
        if parent.is_some_and(|parent| !folders.contains_key(parent)) {
            return Some(Fault::MissingParent);
        }
        if folder.kind == FolderKind::Shared
            && !folder.in_trash()
            && !names.insert((parent, forms.form(&folder.name)))
        {
            return Some(Fault::SameName);
        }
    }
    let mut acyclic: BTreeSet<&str> = BTreeSet::new();
    for folder in folders.values() {
        let mut path: Vec<&str> = Vec::new();
        let mut current = Some(folder);
        while let Some(at) = current {
            let id = at.id.as_str();
            if acyclic.contains(id) {
                break;
            }
            if path.contains(&id) {
                return Some(Fault::Cycle);
            }
            path.push(id);
            current = at
                .parent
                .as_ref()
                .and_then(|parent| folders.get(parent.as_str()));
        }
        acyclic.extend(path);
    }
    None
}

/// The folders of the part `name` of `bucket`, read and checked (CON-50.4).
async fn read_part(
    store: &dyn ObjectStore,
    bucket: u8,
    name: &crate::sequence::ContentName,
) -> Result<Vec<Folder>, Failure> {
    let ReadOutcome::Found(bytes) = read_content(store, name, PART_LIMITS.bytes).await? else {
        return Err(corrupt());
    };
    // The parts are read strictly on threads of their own: a tree of 10 000 folders takes the
    // processor for long (STO-12.7).
    tokio::task::spawn_blocking(move || checked_part(bucket, &bytes))
        .await
        .map_err(|_| Failure::internal())?
}

/// The folders of the part `bytes` of `bucket`, checked (CON-50.4).
fn checked_part(bucket: u8, bytes: &[u8]) -> Result<Vec<Folder>, Failure> {
    let (written, folders) = part_folders(bytes)?;
    let ordered = folders
        .windows(2)
        .all(|pair| pair[0].id.as_str().as_bytes() < pair[1].id.as_str().as_bytes());
    if written != bucket || !ordered || folders.iter().any(|folder| bucket_of(&folder.id) != bucket)
    {
        return Err(corrupt());
    }
    Ok(folders)
}

/// Reads the folder tree: the end of `folders`, its state, and every part it names (STO-3.13,
/// CON-50.4). Names are compared in the form `forms` gives. It writes nothing.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step or a part is damaged or absent, a part's `bucket` differs from
/// the one the body gives it or from the bucket of one of its folders, its folders are not in
/// increasing byte order of `id`, an `id` appears twice, a `parent` names no folder, the
/// parents form a cycle, or two shared folders of one parent have the same name (CON-50.4);
/// otherwise the failure of the store.
pub async fn read_tree(store: &dyn ObjectStore, forms: &dyn NameForm) -> Result<HeldTree, Failure> {
    let last = end_of(store, &folders_sequence()?).await?;
    let mut held = HeldTree {
        last: last.clone(),
        state: None,
        folders: BTreeMap::new(),
        parts: BTreeMap::new(),
    };
    let Some(state) = state_of(store, last).await? else {
        return Ok(held);
    };
    let named = parts_of(&state)?;
    let reads = named
        .iter()
        .map(|(bucket, name)| -> ReadFuture<'_, _> { Box::pin(read_part(store, *bucket, name)) });
    let mut parts = Several::new(reads);
    while let Some(folders) = parts.next().await {
        for folder in folders? {
            let id = folder.id.as_str().to_owned();
            if held.folders.insert(id, folder).is_some() {
                return Err(corrupt());
            }
        }
    }
    if fault_of(&held.folders, forms).is_some() {
        return Err(corrupt());
    }
    drop(parts);
    held.parts = named;
    held.state = Some(state);
    Ok(held)
}
