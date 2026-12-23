//! A checked configuration: the value of every key of the registry (issue #28, 2.5; CFG-1.8).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::duration::Duration;
use crate::forms::{Credentials, Destination, IssuerEntry};
use crate::key::KeyPath;
use crate::kind::Value;
use crate::secret::SecretReference;
use crate::size::Size;

/// The value of every key of the registry, from the file, from its default or from a rule of
/// the registry (CFG-1.8). A required key of a table the file does not use, and a key without a
/// default the file leaves out, have no value. It also knows which keys the file wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configuration {
    /// The values, by key.
    values: BTreeMap<KeyPath, Value>,
    /// The keys the file wrote.
    written: BTreeSet<KeyPath>,
}

impl Configuration {
    /// The configuration of `values`, of which the file wrote `written`.
    pub(crate) const fn new(values: BTreeMap<KeyPath, Value>, written: BTreeSet<KeyPath>) -> Self {
        Self { values, written }
    }

    /// Whether the file wrote the key `path`.
    #[must_use]
    pub fn is_written(&self, path: &KeyPath) -> bool {
        self.written.contains(path)
    }

    /// Whether the file wrote a key of `table`.
    #[must_use]
    pub fn is_table_written(&self, table: &str) -> bool {
        self.written.iter().any(|path| path.table() == table)
    }

    /// Gives the key `path` the value `value`, in place of the one it had.
    pub(crate) fn set(&mut self, path: KeyPath, value: Value) {
        self.values.insert(path, value);
    }

    /// Takes away the value of the key `path`.
    pub(crate) fn remove(&mut self, path: &KeyPath) {
        self.values.remove(path);
    }

    /// Every key that has a value, with its value, ordered by table then key.
    pub fn values(&self) -> impl Iterator<Item = (&KeyPath, &Value)> {
        self.values.iter()
    }

    /// The value of the key `path`, if it has one.
    #[must_use]
    pub fn value(&self, path: &KeyPath) -> Option<&Value> {
        self.values.get(path)
    }

    /// The boolean of the key `path`, if it has one of that kind.
    #[must_use]
    pub fn boolean(&self, path: &KeyPath) -> Option<bool> {
        match self.value(path)? {
            Value::Boolean(value) => Some(*value),
            _ => None,
        }
    }

    /// The integer of the key `path`, if it has one of that kind.
    #[must_use]
    pub fn integer(&self, path: &KeyPath) -> Option<i64> {
        match self.value(path)? {
            Value::Integer(value) => Some(*value),
            _ => None,
        }
    }

    /// The text of the key `path`, if it has one of that kind.
    #[must_use]
    pub fn text(&self, path: &KeyPath) -> Option<&str> {
        match self.value(path)? {
            Value::Text(value) => Some(value),
            _ => None,
        }
    }

    /// The duration of the key `path`, if it has one of that kind.
    #[must_use]
    pub fn duration(&self, path: &KeyPath) -> Option<&Duration> {
        match self.value(path)? {
            Value::Duration(value) => Some(value),
            _ => None,
        }
    }

    /// The size of the key `path`, if it has one of that kind.
    #[must_use]
    pub fn size(&self, path: &KeyPath) -> Option<&Size> {
        match self.value(path)? {
            Value::Size(value) => Some(value),
            _ => None,
        }
    }

    /// The word chosen for the key `path`, if it has one of that kind.
    #[must_use]
    pub fn choice(&self, path: &KeyPath) -> Option<&'static str> {
        match self.value(path)? {
            Value::Choice(value) => Some(value),
            _ => None,
        }
    }

    /// The items of the list of the key `path`, if it has one of that kind.
    #[must_use]
    pub fn list(&self, path: &KeyPath) -> Option<&[Value]> {
        match self.value(path)? {
            Value::List(items) => Some(items),
            _ => None,
        }
    }

    /// The word of each group of the key `path`, if it has a mapping (REL-3.5).
    ///
    /// ```
    /// use ceyx_configuration::{KeyPath, Registry, read};
    ///
    /// let mapping = KeyPath::parse("roles.mapping").unwrap();
    /// let folder = if cfg!(windows) { "C:\\ceyx" } else { "/srv/ceyx" };
    /// let configuration = read(
    ///     &format!("[storage]\nfolder = '{folder}'\n"),
    ///     &Registry::installation(),
    /// )
    /// .unwrap();
    /// assert!(configuration.mapping(&mapping).is_none());
    /// ```
    #[must_use]
    pub fn mapping(&self, path: &KeyPath) -> Option<&BTreeMap<String, &'static str>> {
        match self.value(path)? {
            Value::Mapping(mapping) => Some(mapping),
            _ => None,
        }
    }

    /// The issuer entries of `identity.issuers`, in their order (REL-3.4); none when the
    /// configuration has none.
    ///
    /// ```
    /// use ceyx_configuration::{Registry, read};
    ///
    /// let folder = if cfg!(windows) { "C:\\ceyx" } else { "/srv/ceyx" };
    /// let file = format!("[storage]\nfolder = '{folder}'\n");
    /// let configuration = read(&file, &Registry::installation()).unwrap();
    /// assert_eq!(configuration.issuers().count(), 0);
    /// ```
    pub fn issuers(&self) -> impl Iterator<Item = &IssuerEntry> {
        let entries = KeyPath::known("identity", "issuers");
        self.values
            .get(&entries)
            .into_iter()
            .flat_map(|value| match value {
                Value::List(items) => items.as_slice(),
                _ => &[],
            })
            .filter_map(|item| match item {
                Value::IssuerEntry(entry) => Some(&**entry),
                _ => None,
            })
    }

    /// The reference to the secret of the key `path`, if it has one of that kind.
    #[must_use]
    pub fn secret(&self, path: &KeyPath) -> Option<&SecretReference> {
        match self.value(path)? {
            Value::Secret(reference) => Some(reference),
            _ => None,
        }
    }

    /// The path of the key `path`, if it has one of that kind.
    #[must_use]
    pub fn path(&self, path: &KeyPath) -> Option<&Path> {
        match self.value(path)? {
            Value::Path(value) => Some(value),
            _ => None,
        }
    }

    /// The address of the key `path`, if it has one of that kind.
    #[must_use]
    pub fn address(&self, path: &KeyPath) -> Option<&str> {
        match self.value(path)? {
            Value::Address(value) => Some(value),
            _ => None,
        }
    }

    /// The destination of the key `path`, if it has one of that kind.
    #[must_use]
    pub fn destination(&self, path: &KeyPath) -> Option<&Destination> {
        match self.value(path)? {
            Value::Destination(value) => Some(value),
            _ => None,
        }
    }

    /// The credentials of the key `path`, if it has one of that kind.
    #[must_use]
    pub fn credentials(&self, path: &KeyPath) -> Option<&Credentials> {
        match self.value(path)? {
            Value::Credentials(value) => Some(value),
            _ => None,
        }
    }
}
