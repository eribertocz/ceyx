//! What an act tried in `try` mode would change in access: each group whose level changes on
//! the folder and on each folder under it (CON-17.4, CON-63).

use std::collections::{BTreeMap, BTreeSet};

use ceyx_contracts::document::{Identifier, SafeInteger};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    AccessPreviewAct, AccessPreviewChange, AccessPreviewChangeAfter, AccessPreviewChangeBefore,
    AccessPreviewContract, AccessPreviewDocument,
};
use ceyx_roles::{Effective, FolderGrants, Grant, Level, RoleGrants};
use ceyx_storage::store::ObjectStore;
use ceyx_storage::tree::{Folder, FolderKind, HeldTree};

use super::grants::{StoredGrants, read_folder_grants};

/// The most changes of an access preview (CON-63.4). They keep it under its 2 MiB: a change holds
/// a group of at most 256 characters, 1 536 bytes when each is written escaped.
const MOST_CHANGES: usize = 1_000;

/// The one version of `ceyx.access_preview` this server writes.
const PREVIEW_VERSION: &str = "1.0.0";

/// The grants of the folders an act tries, by `id`, read from storage.
pub(super) type GrantsById = BTreeMap<String, Vec<Grant>>;

/// The folder `id` and every folder under it in `tree`, in increasing byte order of `id`.
pub(super) fn subtree<'a>(tree: &'a HeldTree, id: &Identifier) -> Vec<&'a Folder> {
    let mut held: BTreeSet<&str> = BTreeSet::from([id.as_str()]);
    let mut grew = true;
    while grew {
        grew = false;
        for folder in tree.folders() {
            let inside = folder
                .parent
                .as_ref()
                .is_some_and(|parent| held.contains(parent.as_str()));
            if inside && held.insert(folder.id.as_str()) {
                grew = true;
            }
        }
    }
    tree.folders()
        .filter(|folder| held.contains(folder.id.as_str()))
        .collect()
}

/// Reads the grants of every shared folder of `tree` (STO-5.4): those an act tried needs are
/// the folder, the folders under it and the folders above its old and new places.
///
/// # Errors
///
/// The failures of [`read_folder_grants`].
pub(super) async fn read_all_grants(
    store: &dyn ObjectStore,
    folders: impl Iterator<Item = &Folder>,
) -> Result<GrantsById, Failure> {
    let mut grants = GrantsById::new();
    for folder in folders.filter(|folder| folder.kind == FolderKind::Shared) {
        if let StoredGrants::Open { grants: held, .. } =
            read_folder_grants(store, &folder.id).await?
        {
            grants.insert(folder.id.as_str().to_owned(), held);
        }
    }
    Ok(grants)
}

/// The access to `start` when each folder's parent is what `parent_of` says and its grants
/// what `grants` holds: empty under a personal folder, which gives no group access.
pub(super) fn effective_with(
    tree: &HeldTree,
    start: &Identifier,
    parent_of: &(dyn Fn(&Folder) -> Option<Identifier> + Sync),
    grants: &GrantsById,
    roles: &RoleGrants,
) -> Effective {
    let mut chain: Vec<(Identifier, &[Grant])> = Vec::new();
    let mut current = tree.folder(start);
    while let Some(folder) = current
        && chain.len() <= tree.folders().count()
    {
        if folder.kind != FolderKind::Shared {
            return Effective::default();
        }
        let held = grants
            .get(folder.id.as_str())
            .map_or(&[][..], Vec::as_slice);
        chain.push((folder.id.clone(), held));
        current = parent_of(folder).and_then(|parent| tree.folder(&parent));
    }
    let chain: Vec<FolderGrants<'_>> = chain
        .iter()
        .map(|(id, grants)| FolderGrants { id, grants })
        .collect();
    Effective::of(&chain, roles)
}

/// A folder of a preview: its access before and after the act, and whether the person who
/// asks has `grant` on it, so that its changes are listed (CON-63.1).
pub(super) struct Tried {
    /// The folder.
    pub(super) id: Identifier,
    /// The access before.
    pub(super) before: Effective,
    /// The access after.
    pub(super) after: Effective,
    /// Whether its changes are listed.
    pub(super) listed: bool,
}

/// The level of each group in `effective`.
fn levels(effective: &Effective) -> BTreeMap<&str, Level> {
    effective
        .grants()
        .iter()
        .map(|row| (row.group.as_str(), row.level))
        .collect()
}

/// The changes of one folder, in increasing order of `group`.
fn changes_of(tried: &Tried) -> Result<Vec<AccessPreviewChange>, Failure> {
    let (before, after) = (levels(&tried.before), levels(&tried.after));
    let groups: BTreeSet<&str> = before.keys().chain(after.keys()).copied().collect();
    let mut changes = Vec::new();
    for group in groups {
        let (was, will) = (before.get(group), after.get(group));
        if was == will {
            continue;
        }
        changes.push(AccessPreviewChange {
            after: will
                .map(|level| AccessPreviewChangeAfter::from_text(level.name()))
                .map(|level| level.ok_or_else(Failure::internal))
                .transpose()?,
            before: was
                .map(|level| AccessPreviewChangeBefore::from_text(level.name()))
                .map(|level| level.ok_or_else(Failure::internal))
                .transpose()?,
            entry: None,
            folder: Some(tried.id.clone()),
            group: group.to_owned(),
        });
    }
    Ok(changes)
}

/// The access preview of `act` over `tried` (CON-63.1 to CON-63.4): the changes of the folders
/// listed, ordered by `id` of the folder then by `group`, at most 1 000, and how many more.
///
/// # Errors
///
/// [`Failure::internal`] when a level or a count has no form in the contract, which they have.
pub(super) fn access_preview(
    act: AccessPreviewAct,
    mut tried: Vec<Tried>,
) -> Result<AccessPreviewDocument, Failure> {
    tried.sort_by(|left, right| left.id.as_str().cmp(right.id.as_str()));
    let mut changes = Vec::new();
    for folder in tried.iter().filter(|folder| folder.listed) {
        changes.extend(changes_of(folder)?);
    }
    let omitted = changes.len().saturating_sub(MOST_CHANGES);
    changes.truncate(MOST_CHANGES);
    let changes_omitted = if omitted == 0 {
        None
    } else {
        Some(
            i64::try_from(omitted)
                .ok()
                .and_then(SafeInteger::new)
                .ok_or_else(Failure::internal)?,
        )
    };
    Ok(AccessPreviewDocument {
        act,
        changes,
        changes_omitted,
        contract: AccessPreviewContract::CeyxAccessPreview,
        contract_version: PREVIEW_VERSION.to_owned(),
    })
}

/// The access preview of `move` of the entry `entry` (CON-63.1): each group whose level on the
/// entry changes, from `before`, the access of its folder now, to `after`, that of the folder
/// reached; listed only when `listed`, that is when the person has `grant` on both folders.
///
/// # Errors
///
/// [`Failure::internal`] when a level or a count has no form in the contract, which they have.
pub fn entry_access_preview(
    entry: &Identifier,
    before: &Effective,
    after: &Effective,
    listed: bool,
) -> Result<AccessPreviewDocument, Failure> {
    let tried = Tried {
        id: entry.clone(),
        before: before.clone(),
        after: after.clone(),
        listed,
    };
    let mut preview = access_preview(AccessPreviewAct::Move, vec![tried])?;
    for change in &mut preview.changes {
        change.entry = change.folder.take();
    }
    Ok(preview)
}
