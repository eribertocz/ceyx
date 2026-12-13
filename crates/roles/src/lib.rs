//! Roles (8.5, number 17): groups to roles; folder permissions.
//!
//! Ceyx has no accounts of its own (ROL-1.1): a person's role is worked out from the groups
//! the identity provider sends.
//!
//! - [`Groups`]: the groups of a person, read from the value of the groups claim; a claim that
//!   is missing or is not a list of texts gives no groups (SGN-6.3).
//! - [`RoleGrants`]: which group grants which [`Role`], from the table `roles` of the
//!   configuration (ROL-1.2). [`RoleGrants::role_of`] gives the highest role among the
//!   person's groups (ROL-1.4, SGN-6.2), matching each group by exact text (SGN-6.1), or
//!   [`NoRole`] when no group gives one: closed by default (ROL-1.3).

mod grants;
mod groups;
mod role;

pub use grants::{NoRole, RoleGrants};
pub use groups::Groups;
pub use role::Role;

#[cfg(test)]
mod tests;
