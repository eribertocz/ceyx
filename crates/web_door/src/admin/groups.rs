//! The groups the configuration names (`roles`, `roles.shareable_groups`), in its order: what
//! "Groups used" of the area People keeps of a token (CON-67.3).

use ceyx_configuration::{Configuration, KeyPath, Value};
use ceyx_roles::Groups;

/// The table of the roles and of the shareable groups (CFG-3.7, CFG-3.8).
const ROLES_TABLE: &str = "roles";

/// The keys of the table, in the order of the registry: the three roles, then the shareable
/// groups (CFG-3.7, CFG-3.8).
const KEYS: [&str; 4] = ["administrators", "authors", "readers", "shareable_groups"];

/// The most groups listed of a person (CON-67.3).
const MOST_GROUPS: usize = 100;

/// The groups the configuration names, each once, in its order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NamedGroups(Vec<String>);

impl NamedGroups {
    /// The groups of `roles.administrators`, `.authors`, `.readers` and
    /// `.shareable_groups` of `configuration`, in that order, each list in its own order and
    /// each group once.
    #[must_use]
    pub fn from_configuration(configuration: &Configuration) -> Self {
        let mut named: Vec<String> = Vec::new();
        for key in KEYS {
            let values = KeyPath::from_parts(ROLES_TABLE, key)
                .and_then(|path| configuration.list(&path))
                .unwrap_or_default();
            for value in values {
                let group = match value {
                    Value::Text(group) => group.clone(),
                    Value::ShareableGroup(shareable) => shareable.group().to_owned(),
                    _ => continue,
                };
                if !named.contains(&group) {
                    named.push(group);
                }
            }
        }
        Self(named)
    }

    /// The groups of `groups` the configuration names, in its order, at most 100 (CON-67.3); a
    /// group it does not name is left out.
    #[must_use]
    pub fn used(&self, groups: &Groups) -> Vec<String> {
        self.0
            .iter()
            .filter(|named| groups.iter().any(|group| group == named.as_str()))
            .take(MOST_GROUPS)
            .cloned()
            .collect()
    }
}
