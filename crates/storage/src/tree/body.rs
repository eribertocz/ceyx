//! The body of a step of `folders`, a `ceyx.folder_tree` (CON-49.2), and the content of its
//! parts, `ceyx.folder_tree_part` (CON-50.2), read and written strictly.

use std::collections::BTreeMap;

use ceyx_contracts::document::{ContractName, SafeInteger, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    FolderTreeContentName, FolderTreeContract, FolderTreeDocument, FolderTreePartContract,
    FolderTreePartDocument, FolderTreePartFolder, FolderTreePartFolderKind, FolderTreePartPerson,
    FolderTreePartTrashState, FolderTreePartsItem, StepBody, read_folder_tree,
    read_folder_tree_part, write_folder_tree, write_folder_tree_part,
};

use super::folder::{Folder, FolderKind, FolderOwner, FolderTrash};
use crate::removal::strict::{
    BODY_VERSION, ContractLimits, read_strict, state_body, state_document,
};
use crate::removal::{content_name_of, written_parts};
use crate::sequence::{ContentName, Step};
use crate::store::corrupt;

/// The limits of a `ceyx.folder_tree` (CON-49.5): 64 KB, depth 4.
const TREE_LIMITS: ContractLimits = ContractLimits {
    bytes: 64_000,
    depth: 4,
};

/// The limits of a `ceyx.folder_tree_part` (CON-50.4): 64 MB, depth 4.
pub(super) const PART_LIMITS: ContractLimits = ContractLimits {
    bytes: 64_000_000,
    depth: 4,
};

/// The content name of the part of each bucket the state step `step` of `folders` names
/// (CON-49.2): each bucket once, in increasing order.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the step is not a `state` holding a `ceyx.folder_tree`, or its
/// buckets are not each once in increasing order (CON-49.2).
pub(super) fn parts_of(step: &Step) -> Result<BTreeMap<u8, ContentName>, Failure> {
    let read = state_document(step, ContractName::FolderTree, TREE_LIMITS)?;
    let document = read_folder_tree(&read).map_err(|_| corrupt())?;
    let mut parts = BTreeMap::new();
    for part in &document.parts {
        let bucket = u8::try_from(part.bucket.get()).map_err(|_| corrupt())?;
        if parts
            .last_key_value()
            .is_some_and(|(last, _)| *last >= bucket)
        {
            return Err(corrupt());
        }
        let name =
            content_name_of(&part.content.sha256, part.content.generation).ok_or_else(corrupt)?;
        parts.insert(bucket, name);
    }
    Ok(parts)
}

/// The body of a step of `folders` naming `parts` (CON-49.2).
///
/// # Errors
///
/// [`Failure::internal`] when the body would not read back, which its form excludes.
pub(super) fn tree_body(parts: &BTreeMap<u8, ContentName>) -> Result<StepBody, Failure> {
    let mut written = Vec::with_capacity(parts.len());
    for (bucket, name) in parts {
        let (sha256, generation) = written_parts(name)?;
        written.push(FolderTreePartsItem {
            bucket: SafeInteger::new(i64::from(*bucket)).ok_or_else(Failure::internal)?,
            content: FolderTreeContentName { generation, sha256 },
        });
    }
    let tree = write_folder_tree(&FolderTreeDocument {
        contract: FolderTreeContract::CeyxFolderTree,
        contract_version: BODY_VERSION.to_owned(),
        parts: written,
    });
    state_body(tree, ContractName::FolderTree, TREE_LIMITS, |read| {
        read_folder_tree(read).is_ok()
    })
}

/// The folder `written` holds.
fn folder_of(written: FolderTreePartFolder) -> Result<Folder, Failure> {
    let kind = match (written.kind, written.owner, written.last_used_on) {
        (FolderTreePartFolderKind::Shared, None, None) => FolderKind::Shared,
        (FolderTreePartFolderKind::Personal, Some(owner), Some(last_used_on)) => {
            FolderKind::Personal {
                owner: FolderOwner {
                    issuer: owner.issuer,
                    subject: owner.subject,
                },
                last_used_on,
            }
        }
        _ => return Err(corrupt()),
    };
    Ok(Folder {
        id: written.id,
        name: written.name,
        parent: written.parent,
        kind,
        trash: written.trash.map(|trash| FolderTrash {
            since: trash.since,
            until: trash.until,
            from: trash.from,
            with: trash.with,
            by: FolderOwner {
                issuer: trash.by.issuer,
                subject: trash.by.subject,
            },
        }),
    })
}

/// `folder` as a part writes it.
fn written_folder(folder: &Folder) -> FolderTreePartFolder {
    let (kind, owner, last_used_on) = match &folder.kind {
        FolderKind::Shared => (FolderTreePartFolderKind::Shared, None, None),
        FolderKind::Personal {
            owner,
            last_used_on,
        } => (
            FolderTreePartFolderKind::Personal,
            Some(FolderTreePartPerson {
                issuer: owner.issuer.clone(),
                subject: owner.subject.clone(),
            }),
            Some(last_used_on.clone()),
        ),
    };
    FolderTreePartFolder {
        id: folder.id.clone(),
        kind,
        last_used_on,
        name: folder.name.clone(),
        owner,
        parent: folder.parent.clone(),
        trash: folder.trash.as_ref().map(|trash| FolderTreePartTrashState {
            by: FolderTreePartPerson {
                issuer: trash.by.issuer.clone(),
                subject: trash.by.subject.clone(),
            },
            from: trash.from.clone(),
            since: trash.since.clone(),
            until: trash.until.clone(),
            with: trash.with.clone(),
        }),
    }
}

/// The bucket and the folders of the part `bytes`, in the order the part gives them.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when `bytes` is not a `ceyx.folder_tree_part` within 64 MB (CON-50.4).
pub(super) fn part_folders(bytes: &[u8]) -> Result<(u8, Vec<Folder>), Failure> {
    let read = read_strict(bytes, ContractName::FolderTreePart, PART_LIMITS).ok_or_else(corrupt)?;
    let document = read_folder_tree_part(&read).map_err(|_| corrupt())?;
    let bucket = u8::try_from(document.bucket.get()).map_err(|_| corrupt())?;
    let folders = document
        .folders
        .into_iter()
        .map(folder_of)
        .collect::<Result<_, _>>()?;
    Ok((bucket, folders))
}

/// The canonical bytes of the part of `bucket` holding `folders`, in the order given
/// (CON-50.2).
///
/// # Errors
///
/// [`Failure::internal`] when the bucket is not a safe integer, which its range excludes.
pub(super) fn part_bytes<'a>(
    bucket: u8,
    folders: impl Iterator<Item = &'a Folder>,
) -> Result<Vec<u8>, Failure> {
    let document = FolderTreePartDocument {
        bucket: SafeInteger::new(i64::from(bucket)).ok_or_else(Failure::internal)?,
        contract: FolderTreePartContract::CeyxFolderTreePart,
        contract_version: BODY_VERSION.to_owned(),
        folders: folders.map(written_folder).collect(),
    };
    Ok(canonical_bytes(&write_folder_tree_part(&document)))
}
