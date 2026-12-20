//! Roles (8.5, number 17): groups to roles; folder permissions.
//!
//! Ceyx has no accounts of its own (ROL-1.1): a person's role is worked out from the groups
//! the identity provider sends. Roles reads no storage, index or feed: its callers give it the
//! folders, the grants and the place of what they ask about.
//!
//! - [`Groups`]: the groups of a person, read from the value of the groups claim; a claim that
//!   is missing or is not a list of texts gives no groups (SGN-6.3).
//! - [`RoleGrants`]: which group grants which [`Role`], from the table `roles` of the
//!   configuration (ROL-1.2). [`RoleGrants::role_of`] gives the highest role among the
//!   person's groups (ROL-1.4, SGN-6.2), matching each group by exact text (SGN-6.1), or
//!   [`NoRole`] when no group gives one: closed by default (ROL-1.3).
//! - [`Action`]: the closed list of ROL-2.5, and the actions of this version (CON-12.12).
//! - [`Level`] and [`Grant`]: the levels of folder permissions and the grants of a folder
//!   (ROL-3.1, ROL-3.2); [`DeclaredGroups`] refuses a grant to a group not declared (CON-17.1).
//! - [`Effective`]: every group with access to a folder, its highest level and where it comes
//!   from (ROL-3.3, CON-17.2, CON-17.3).
//! - [`may`]: the actions a session may do on a folder or an entry, in the order of ROL-2.5
//!   (ROL-9); [`may_act`]: whether it may create, rename, move or delete a folder (ROL-9.3,
//!   ROL-9.4).

mod action;
mod acts;
mod declared;
mod effective;
mod grants;
mod groups;
mod level;
mod may;
mod role;
mod session;

pub use action::Action;
pub use acts::{FolderAct, Parent, may_act};
pub use declared::DeclaredGroups;
pub use effective::{Effective, EffectiveGrant, FolderGrants};
pub use grants::{NoRole, RoleGrants};
pub use groups::Groups;
pub use level::{Grant, Level};
pub use may::{Item, Left, Place, may};
pub use role::Role;
pub use session::{Acting, Actions, Asker, Person};

#[cfg(test)]
mod tests;
