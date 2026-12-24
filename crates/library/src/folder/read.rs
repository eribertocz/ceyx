//! A folder read by one person: what they receive of it, or not found (CON-17.5, CON-17.6,
//! ROL-9.6, ROL-10.1).

use std::sync::Arc;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{Date, FolderDocument};
use ceyx_roles::{Action, Asker, Item, RoleGrants};
use ceyx_storage::sequence::end_after;
use ceyx_storage::store::ObjectStore;
use ceyx_storage::tree::{FolderOwner, HeldTree, KeptTree, NameForm};

use super::document::deliver;
use super::id::personal_folder_id_in;
use super::personal::{new_personal_folder, personal_folder_name};
use super::place::read_place;
use super::recover::trashed_may;

/// The day an unstored personal folder is read with: `last_used_on` is no field of
/// `ceyx.folder` and takes no part in its identity (CON-50.1).
const UNSTORED_DAY: &str = "1970-01-01";

/// What reading a folder needs: the store, the form of names, the roles of groups and the parts
/// of the tree already verified.
#[derive(Clone, Copy)]
pub struct FolderReading<'a> {
    /// The store.
    pub store: &'a dyn ObjectStore,
    /// The form of CNV-4.2 of names (STO-3.13).
    pub forms: &'a dyn NameForm,
    /// Which group grants which role (ROL-1.2, CON-17.3).
    pub roles: &'a RoleGrants,
    /// What the server keeps of the folder tree (STO-3.13).
    pub kept: &'a KeptTree,
}

/// The person who asks: their session and their name in `ceyx.person`, if any.
#[derive(Clone, Copy, Debug)]
pub struct Viewer<'a> {
    /// The session (ROL-9.1).
    pub asker: Asker<'a>,
    /// The person's name in `ceyx.person` (ROL-10.2).
    pub name: Option<&'a str>,
}

impl Viewer<'_> {
    /// The person as the owner of a personal folder.
    #[must_use]
    pub fn owner(&self) -> FolderOwner {
        FolderOwner {
            issuer: self.asker.person.issuer.clone(),
            subject: self.asker.person.subject.clone(),
        }
    }
}

impl FolderReading<'_> {
    /// The folder tree as storage holds it now: its last step read, and the parts that changed
    /// since the ones kept (STO-3.13, STO-5.4).
    ///
    /// # Errors
    ///
    /// The failures of [`KeptTree::read`].
    pub(crate) async fn tree(&self) -> Result<Arc<HeldTree>, Failure> {
        self.kept.read(self.store, self.forms).await
    }
}

/// `CYX_LIB_NOT_FOUND`: the same answer for "does not exist" and "may not be seen" (PRI-8).
fn not_found() -> Failure {
    Failure::new(ErrorCode::LIB_NOT_FOUND)
}

/// The folder tree as storage holds it now, when the caller read it before as `read`
/// (STO-5.4): one read confirms that no step follows the last one of `read` (STO-3.5), and then
/// the tree is `read` itself, since a step holds the whole tree and never changes (STO-3.13);
/// otherwise it is read again, with the parts that changed.
///
/// # Errors
///
/// The failures of [`KeptTree::read`].
pub(crate) async fn read_tree_again(
    reading: FolderReading<'_>,
    read: &Arc<HeldTree>,
) -> Result<Arc<HeldTree>, Failure> {
    if let Some(last) = read.last()
        && end_after(reading.store, last.clone()).await? == *last
    {
        return Ok(Arc::clone(read));
    }
    reading.tree().await
}

/// The folder `id` as `viewer` receives it, read from storage (STO-5.4): its name and their own
/// `may`, and `grants` and `effective` only with `grant` (CON-17.6). A personal folder is seen
/// only by its owner while their role has `personal_folder`, and by someone with
/// `library_admin` as its existence (CON-17.5, ROL-9.6). The owner's personal folder that is
/// not stored yet is read as an empty folder, under the `id` it will be stored with (ROL-10.1).
/// A folder deleted, in the trash bin, is read with its `trash` by whoever may recover it, its
/// `may` only `folders`; a folder sent there with another one is not found (CON-66.2).
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` when the folder does not exist or may not be seen; the failures of the
/// store.
pub async fn read_folder(
    reading: FolderReading<'_>,
    viewer: &Viewer<'_>,
    id: &Identifier,
) -> Result<FolderDocument, Failure> {
    let tree = reading.tree().await?;
    let Some(folder) = tree.folder(id) else {
        let owner = viewer.owner();
        if *id != personal_folder_id_in(&tree, &owner)?
            || !viewer.asker.may_ever(Action::PersonalFolder)
        {
            return Err(not_found());
        }
        let day = Date::parse(UNSTORED_DAY).ok_or_else(Failure::internal)?;
        let name = personal_folder_name(viewer.name, &owner);
        let folder = new_personal_folder(id.clone(), &owner, name, day);
        let may = ceyx_roles::may(
            &viewer.asker,
            Item::Folder,
            ceyx_roles::Place::Personal(viewer.asker.person),
        );
        return deliver(&folder, &[], None, &may);
    };
    let place = read_place(reading.store, &tree, id).await?;
    if folder.in_trash() {
        let may = trashed_may(reading, viewer, &tree, folder).await?;
        if may.is_empty() {
            return Err(not_found());
        }
        return deliver(folder, place.own_grants(), None, &may);
    }
    let may = place.may(&viewer.asker, Item::Folder, reading.roles);
    if may.is_empty() {
        return Err(not_found());
    }
    let effective = place.effective(reading.roles);
    deliver(folder, place.own_grants(), effective.as_ref(), &may)
}
