//! The form shareable group of CFG-1.7: `{ group = "<group>", name = "<text>" }`, a group
//! dashboards can be shared with and the name people see for it (CFG-3.8, ROL-1.5).

use crate::check::check_value;
use crate::finding::{ConfigurationCode, Finding};
use crate::kind::{Value, ValueKind};

/// The key of the group of a shareable group.
const GROUP: &str = "group";
/// The key of the name of a shareable group.
const NAME: &str = "name";
/// The keys of a shareable group, in their order: what a finding at the item accepts.
pub(crate) const SHAREABLE_GROUP_KEYS: [&str; 2] = [GROUP, NAME];
/// The form group: 1 to 256 characters (CFG-1.7).
const GROUP_KIND: ValueKind = ValueKind::Text {
    least: 1,
    most: 256,
};
/// The form text: 1 to 64 characters (CFG-1.7).
const NAME_KIND: ValueKind = ValueKind::Text { least: 1, most: 64 };

/// A group dashboards can be shared with, and the name people see for it (CFG-3.8, ROL-1.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShareableGroup {
    /// The group, compared by exact text (SGN-6.1).
    group: String,
    /// The name people see for the group.
    name: String,
}

impl ShareableGroup {
    /// The group, compared by exact text (SGN-6.1).
    ///
    /// ```
    /// use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, Value, ValueKind, read};
    ///
    /// let path = KeyPath::parse("example.key").unwrap();
    /// let kind = ValueKind::List { item: Box::new(ValueKind::ShareableGroup), least: 0, most: 1 };
    /// let key = KeySpec { path: path.clone(), kind, default: KeyDefault::Required };
    /// let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// let configuration = read("[example]\nkey = [{ group = 'sales', name = 'Sales team' }]\n", &registry).unwrap();
    /// let [Value::ShareableGroup(shareable)] = configuration.list(&path).unwrap() else {
    ///     unreachable!("the file writes one shareable group");
    /// };
    /// assert_eq!(shareable.group(), "sales");
    /// ```
    #[must_use]
    pub fn group(&self) -> &str {
        &self.group
    }

    /// The name people see for the group.
    ///
    /// ```
    /// use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, Value, ValueKind, read};
    ///
    /// let path = KeyPath::parse("example.key").unwrap();
    /// let kind = ValueKind::List { item: Box::new(ValueKind::ShareableGroup), least: 0, most: 1 };
    /// let key = KeySpec { path: path.clone(), kind, default: KeyDefault::Required };
    /// let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// let configuration = read("[example]\nkey = [{ group = 'sales', name = 'Sales team' }]\n", &registry).unwrap();
    /// let [Value::ShareableGroup(shareable)] = configuration.list(&path).unwrap() else {
    ///     unreachable!("the file writes one shareable group");
    /// };
    /// assert_eq!(shareable.name(), "Sales team");
    /// ```
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// The shareable group `value` written at `place`, or its findings: one at `place`,
/// accepting `group` and `name`, when it is not a table of exactly those two keys; otherwise
/// one at `place/group` and one at `place/name` for each that is not in its form, accepting
/// its bounds.
pub(crate) fn check_shareable_group(
    value: &toml::Value,
    place: &str,
) -> Result<Value, Vec<Finding>> {
    let table = value.as_table().filter(|table| {
        table.len() == SHAREABLE_GROUP_KEYS.len()
            && SHAREABLE_GROUP_KEYS
                .iter()
                .all(|key| table.contains_key(*key))
    });
    let (Some(group), Some(name)) = (
        table.and_then(|table| table.get(GROUP)),
        table.and_then(|table| table.get(NAME)),
    ) else {
        return Err(vec![Finding::new(
            ConfigurationCode::ConfigInvalid,
            place.to_owned(),
            SHAREABLE_GROUP_KEYS.map(str::to_owned).to_vec(),
        )]);
    };
    let group = check_value(group, &GROUP_KIND, &format!("{place}/{GROUP}"));
    let name = check_value(name, &NAME_KIND, &format!("{place}/{NAME}"));
    match (group, name) {
        (Ok(Value::Text(group)), Ok(Value::Text(name))) => {
            Ok(Value::ShareableGroup(ShareableGroup { group, name }))
        }
        (group, name) => Err([group.err(), name.err()]
            .into_iter()
            .flatten()
            .flatten()
            .collect()),
    }
}

/// The finding of the item `index` of the list at `place` when it is a shareable group whose
/// group an earlier item of `earlier` has: at its `group`, accepting nothing (CFG-3.8).
pub(crate) fn repeated_group(
    earlier: &[Value],
    item: &Value,
    place: &str,
    index: usize,
) -> Option<Finding> {
    let Value::ShareableGroup(shareable) = item else {
        return None;
    };
    let repeated = earlier.iter().any(
        |earlier| matches!(earlier, Value::ShareableGroup(other) if other.group == shareable.group),
    );
    repeated.then(|| {
        Finding::new(
            ConfigurationCode::ConfigInvalid,
            format!("{place}/{index}/{GROUP}"),
            Vec::new(),
        )
    })
}

/// The TOML table of `shareable`: its group and its name.
pub(crate) fn shareable_group_toml(shareable: &ShareableGroup) -> toml::Value {
    let mut table = toml::Table::new();
    table.insert(
        GROUP.to_owned(),
        toml::Value::String(shareable.group.clone()),
    );
    table.insert(NAME.to_owned(), toml::Value::String(shareable.name.clone()));
    toml::Value::Table(table)
}

/// The kinds of the two keys of a shareable group, in their order, for the schema.
pub(crate) const fn shareable_group_kinds() -> [(&'static str, ValueKind); 2] {
    [(GROUP, GROUP_KIND), (NAME, NAME_KIND)]
}
