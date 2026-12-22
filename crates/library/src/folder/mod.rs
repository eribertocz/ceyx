//! The folders of the library: the folder document, what each person receives of it, its acts
//! and the personal folders (CON-17, CON-51, ROL-10).
//!
//! - [`read_folder`]: a folder as one person receives it, read from storage: `grants` and
//!   `effective` only with `grant`, a personal folder only for its owner and, as its
//!   existence, for `library_admin`; the owner's unstored personal folder read as empty
//!   (CON-17.5, CON-17.6, ROL-10.1).
//! - [`run_tree_act`]: `create_folder`, `rename_folder`, `move_folder`, `delete_folder` with
//!   what the folder holds, `recover_folder` and `reassign_personal_folder`, each checked on the
//!   tree read from storage, recorded first and written as one step of the folder tree
//!   (CON-17.7, CON-17.9, CON-17.10, CON-66, STO-3.15).
//! - [`set_grants`], and [`try_set_grants`] and [`try_move_folder`], which answer who would
//!   gain and lose access and change nothing (CON-17.4, CON-51, CON-63).
//! - [`personal_folder_id`], [`personal_folder_id_in`], [`new_shared_folder_id`], [`personal_folder_name`] and
//!   [`unused_personal_folders`]: the `id`s of CON-17.8 and the personal folder of ROL-10.
//!
//! A folder in the trash bin is read only by whoever may recover it, and one sent there with
//! another folder not at all (CON-66.2). Nothing here logs a name or a grant.

mod check;
mod document;
mod grants;
mod grants_act;
mod id;
mod personal;
mod place;
mod preview;
mod read;
mod recover;
mod request;
mod tree_act;
mod witness;

pub use document::{deliver, folder_identity};
pub use grants::{StoredGrants, grants_body, grants_sequence, read_folder_grants};
pub use grants_act::{GrantsRequest, set_grants, try_move_folder, try_set_grants};
pub use id::{new_shared_folder_id, personal_folder_id, personal_folder_id_in};
pub use personal::{
    UnusedPersonalFolder, day_of, new_personal_folder, personal_folder_name,
    unused_personal_folders,
};
pub use place::{FolderPlace, person_of, read_place};
pub use preview::entry_access_preview;
pub(crate) use read::read_tree_again;
pub use read::{FolderReading, Viewer, read_folder};
pub use request::{NewOwner, Requester, TreeRequest};
pub use tree_act::{FolderActs, run_tree_act};
pub(crate) use witness::ActRecords;
pub use witness::Witnesses;

#[cfg(test)]
pub(crate) mod tests;
