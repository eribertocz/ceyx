//! Which group grants which role, from the configuration (ROL-1.2), and the role of a person
//! (ROL-1.3, ROL-1.4).

use std::collections::BTreeSet;

use ceyx_configuration::{Configuration, KeyPath, Value};

use crate::groups::Groups;
use crate::role::Role;

/// The table of the configuration that gives roles to groups (CFG-3.7, SGN-2.5).
const ROLES_TABLE: &str = "roles";

/// The key of the table that gives a role to each group it names (REL-3.5).
const MAPPING_KEY: &str = "mapping";

/// No group of the person gives a role: the person does not get in (ROL-1.3). Sign-in
/// answers it with `CYX_SIGN_NO_ROLE` (SGN-3.8). It says nothing about the groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoRole;

/// The groups each role is given to (ROL-1.2).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RoleGrants {
    /// For each role, from the lowest to the highest, the groups that grant it.
    groups: [BTreeSet<String>; 3],
}

impl RoleGrants {
    /// The grants of the table `roles` of `configuration`: those of the list of each role and
    /// those of `roles.mapping`, which adds to them, so that a group written in both has every
    /// role either gives it (REL-3.5). A key left out grants its role to no group.
    #[must_use]
    pub fn from_configuration(configuration: &Configuration) -> Self {
        let mapping = KeyPath::from_parts(ROLES_TABLE, MAPPING_KEY)
            .and_then(|path| configuration.mapping(&path));
        let mapped = |role: Role| {
            mapping
                .into_iter()
                .flatten()
                .filter(move |(_, word)| **word == role.mapping_word())
                .map(|(group, _)| group.clone())
        };
        Self {
            groups: Role::ALL.map(|role| {
                KeyPath::from_parts(ROLES_TABLE, role.configuration_key())
                    .and_then(|path| configuration.list(&path))
                    .unwrap_or_default()
                    .iter()
                    .filter_map(|value| match value {
                        Value::Text(group) => Some(group.clone()),
                        _ => None,
                    })
                    .chain(mapped(role))
                    .collect()
            }),
        }
    }

    /// The highest role among the roles `groups` grant (ROL-1.4, SGN-6.2), each group matched
    /// by exact text (SGN-6.1); [`NoRole`] when none grants one (ROL-1.3).
    ///
    /// # Errors
    ///
    /// [`NoRole`] when no group of `groups` is given a role.
    pub fn role_of(&self, groups: &Groups) -> Result<Role, NoRole> {
        Role::ALL
            .into_iter()
            .rev()
            .find(|role| {
                let granted = &self.groups[Self::slot(*role)];
                groups.iter().any(|group| granted.contains(group))
            })
            .ok_or(NoRole)
    }

    /// Whether `group`, by exact text, is given the role Reader and no higher role (CON-17.3).
    #[must_use]
    pub fn only_reader(&self, group: &str) -> bool {
        Role::ALL
            .into_iter()
            .rev()
            .find(|role| self.groups[Self::slot(*role)].contains(group))
            == Some(Role::Reader)
    }

    /// The place of `role` in [`Self::groups`].
    const fn slot(role: Role) -> usize {
        match role {
            Role::Reader => 0,
            Role::Author => 1,
            Role::Administrator => 2,
        }
    }
}
