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
    ///
    /// ```
    /// # use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, ValueKind};
    /// use ceyx_configuration::read;
    /// use ceyx_roles::{DeclaredGroups, Grant, Level};
    ///
    /// # let path = KeyPath::parse("roles.shareable_groups").unwrap();
    /// # let kind = ValueKind::List { item: Box::new(ValueKind::ShareableGroup), least: 1, most: 9 };
    /// # let key = KeySpec { path, kind, default: KeyDefault::Optional };
    /// # let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// let file = "[roles]\nshareable_groups = [{ group = 'sales', name = 'Sales team' }]\n";
    /// let configuration = read(file, &registry).unwrap();
    /// let declared = DeclaredGroups::from_configuration(&configuration);
    /// let grant = Grant { group: "sales".to_owned(), level: Level::View };
    /// assert_eq!(declared.check(&[grant]), Ok(()));
    /// assert_ne!(declared, DeclaredGroups::default());
    /// ```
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
    /// ```
    /// # use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, ValueKind};
    /// use ceyx_configuration::read;
    /// use ceyx_roles::{DeclaredGroups, Grant, Level};
    ///
    /// # let path = KeyPath::parse("roles.shareable_groups").unwrap();
    /// # let kind = ValueKind::List { item: Box::new(ValueKind::ShareableGroup), least: 1, most: 9 };
    /// # let key = KeySpec { path, kind, default: KeyDefault::Optional };
    /// # let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// let file = "[roles]\nshareable_groups = [{ group = 'sales', name = 'Sales team' }]\n";
    /// let configuration = read(file, &registry).unwrap();
    /// let declared = DeclaredGroups::from_configuration(&configuration);
    /// let grant = |group: &str| Grant { group: group.to_owned(), level: Level::View };
    /// assert_eq!(declared.check(&[grant("sales")]), Ok(()));
    /// let refusal = declared.check(&[grant("sales"), grant("Sales")]).unwrap_err();
    /// assert_eq!(refusal.code_text(), "CYX_LIB_GROUP_UNKNOWN");
    /// ```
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
