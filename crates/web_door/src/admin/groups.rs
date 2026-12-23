//! The groups the configuration names (`roles`, `roles.mapping`, `roles.shareable_groups`), in its
//! order: what
//! "Groups used" of the area People keeps of a token (CON-67.3).

use ceyx_configuration::{Configuration, KeyPath, Value};
use ceyx_roles::Groups;

/// The table of the roles and of the shareable groups (CFG-3.7, CFG-3.8).
const ROLES_TABLE: &str = "roles";

/// The keys of the table, in the order of "Groups used": the three roles, the roles by group,
/// then the shareable groups (CFG-3.7, REL-3.5, CFG-3.8).
const KEYS: [&str; 5] = [
    "administrators",
    "authors",
    "readers",
    "mapping",
    "shareable_groups",
];

/// The most groups listed of a person (CON-67.3).
const MOST_GROUPS: usize = 100;

/// The groups the configuration names, each once, in its order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NamedGroups(Vec<String>);

impl NamedGroups {
    /// The groups of `roles.administrators`, `.authors`, `.readers`, `.mapping` and
    /// `.shareable_groups` of `configuration`, in that order, each list in its own order, those
    /// of the mapping in byte order (REL-3.5), and each group once.
    #[must_use]
    pub fn from_configuration(configuration: &Configuration) -> Self {
        let mut named: Vec<String> = Vec::new();
        for value in KEYS
            .into_iter()
            .filter_map(|key| KeyPath::from_parts(ROLES_TABLE, key))
            .filter_map(|path| configuration.value(&path))
        {
            for group in groups_of(value) {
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

/// The groups `value` names: those of a list of groups or of shareable groups, in its order, or
/// those of a mapping, in byte order.
fn groups_of(value: &Value) -> Vec<String> {
    match value {
        Value::Text(group) => vec![group.clone()],
        Value::ShareableGroup(shareable) => vec![shareable.group().to_owned()],
        Value::List(items) => items.iter().flat_map(groups_of).collect(),
        Value::Mapping(mapping) => mapping.keys().cloned().collect(),
        _ => Vec::new(),
    }
}
