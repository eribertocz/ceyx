//! The groups the administrator declared that folders can be shared with (ROL-1.5, CON-17.1).

use std::collections::BTreeSet;

use ceyx_configuration::{Configuration, KeyPath, Value};
use ceyx_contracts::error::{ErrorCode, Failure};

use crate::level::Grant;

/// The table and the key of the shareable groups (CFG-3.8).
const SHAREABLE_GROUPS: (&str, &str) = ("roles", "shareable_groups");

/// The groups grants may name (CON-17.1), compared by exact text (SGN-6.1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeclaredGroups(BTreeSet<String>);

impl DeclaredGroups {
    /// The groups of `roles.shareable_groups` of `configuration`; none when it is left out.
    #[must_use]
    pub fn from_configuration(configuration: &Configuration) -> Self {
        Self(
            KeyPath::from_parts(SHAREABLE_GROUPS.0, SHAREABLE_GROUPS.1)
                .and_then(|path| configuration.list(&path))
                .unwrap_or_default()
                .iter()
                .filter_map(|value| match value {
                    Value::ShareableGroup(shareable) => Some(shareable.group().to_owned()),
                    _ => None,
                })
                .collect(),
        )
    }

    /// Checks that every grant of `grants` names a declared group (CON-17.1).
    ///
    /// # Errors
    ///
    /// `CYX_LIB_GROUP_UNKNOWN` when a grant names a group that is not declared.
    pub fn check(&self, grants: &[Grant]) -> Result<(), Failure> {
        if grants.iter().all(|grant| self.0.contains(&grant.group)) {
            Ok(())
        } else {
            Err(Failure::new(ErrorCode::LIB_GROUP_UNKNOWN))
        }
    }
}
