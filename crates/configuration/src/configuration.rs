//! A checked configuration: the value of every key of the registry (issue #28, 2.5).

use std::collections::BTreeMap;

use crate::duration::Duration;
use crate::key::KeyPath;
use crate::kind::Value;
use crate::secret::SecretReference;
use crate::size::Size;

/// The value of every key of the registry, from the file or from its default. A required key
/// of a table the file does not use has no value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configuration {
    /// The values, by key.
    values: BTreeMap<KeyPath, Value>,
}

impl Configuration {
    /// The configuration of `values`.
    pub(crate) const fn new(values: BTreeMap<KeyPath, Value>) -> Self {
        Self { values }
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

    /// The reference to the secret of the key `path`, if it has one of that kind.
    #[must_use]
    pub fn secret(&self, path: &KeyPath) -> Option<&SecretReference> {
        match self.value(path)? {
            Value::Secret(reference) => Some(reference),
            _ => None,
        }
    }
}
