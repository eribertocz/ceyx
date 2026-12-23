//! The folder tree in storage (STO-3.13, CON-49, CON-50).
//!
//! The tree is one sequence, `folders` (STO-2.3), whose every step holds the whole tree: its
//! folders kept in parts, one per bucket, named as content ([`bucket_of`], CON-49.1). Every act
//! on the structure of folders is one step of it, so two such acts never both succeed on the
//! same state. [`read_tree`] reads and checks it whole (CON-50.4), and [`KeptTree`] keeps the parts
//! a server verified, so that it reads only what changed; [`apply`] checks a
//! [`TreeChange`], and [`apply_all`] several in order, on a state and refuses two names among
//! the shared folders of one parent, a cycle and the depth
//! (CON-17.9); [`write_parts`] writes only the part it changed and the body naming the others
//! as they were; [`last_used`] gives the step that records the day a personal folder was last
//! used (CON-49.4); [`TreeAct`] runs it in the order of an act (STO-3.15); [`trash_changes`] and
//! [`recover_changes`] send a folder to the trash bin with every folder under it and bring them
//! back as one (CON-66). Names are compared in
//! the form of CNV-4.2 that the caller gives ([`NameForm`]): storage never folds a name. The
//! parts are read several at once ([`Several`]), as the index reads its own (STO-12.7).
//!
//! Nothing here logs a step, a body or a name.

mod act;
mod body;
mod change;
mod folder;
mod held;
mod kept;
mod read;
mod several;
mod trash;

pub use act::TreeAct;
pub use change::{ChangedTree, TreeChange, apply, apply_all, last_used, write_parts};
pub use folder::{Folder, FolderKind, FolderOwner, FolderTrash, NameForm, bucket_of};
pub use held::HeldTree;
pub use kept::{KeptTree, MOST_KEPT_BYTES};
pub use read::read_tree;
pub use several::{ReadFuture, Several};
pub use trash::{RecoveredInto, TrashTime, recover_changes, returns_into, trash_changes};

#[cfg(test)]
mod tests;
