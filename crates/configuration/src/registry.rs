//! The registry of keys: the closed list of keys a configuration may hold (CFG-1.2).

use std::collections::BTreeSet;

use crate::check::check_value;
use crate::configuration::Configuration;
use crate::effective::to_toml;
use crate::finding::Finding;
use crate::key::KeyPath;
use crate::kind::KeySpec;

/// A rule over several keys, checked only when every single key is valid: the finding it
/// returns, or `None` when the configuration follows it.
pub type CrossRule = fn(&Configuration) -> Option<Finding>;

/// A registry Ceyx cannot build: a programming error of Ceyx, returned as a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryError {
    /// Two keys have this path.
    RepeatedPath(KeyPath),
    /// The default of this key is not a valid value of its own kind.
    DefaultOutOfBounds(KeyPath),
}

/// The closed list of keys a configuration may hold, and its cross rules (CFG-1.2).
#[derive(Clone, Debug)]
pub struct Registry {
    /// The keys, ordered by path.
    keys: Vec<KeySpec>,
    /// The cross rules, in their order.
    cross_rules: Vec<CrossRule>,
}

impl Registry {
    /// The registry of `keys` and `cross_rules`.
    ///
    /// # Errors
    ///
    /// [`RegistryError`] when a path is repeated or a default is not a valid value of its
    /// own kind.
    pub fn new(mut keys: Vec<KeySpec>, cross_rules: Vec<CrossRule>) -> Result<Self, RegistryError> {
        let mut paths = BTreeSet::new();
        for key in &keys {
            if !paths.insert(&key.path) {
                return Err(RegistryError::RepeatedPath(key.path.clone()));
            }
            if let Some(default) = &key.default
                && check_value(&to_toml(default), &key.kind, "").is_err()
            {
                return Err(RegistryError::DefaultOutOfBounds(key.path.clone()));
            }
        }
        keys.sort_by(|first, second| first.path.cmp(&second.path));
        Ok(Self { keys, cross_rules })
    }

    /// The registry of this version of Ceyx. In 0.1.0 it holds no key: each table of CFG-2 to
    /// CFG-9 enters with the version that uses it.
    #[must_use]
    pub const fn installation() -> Self {
        Self {
            keys: Vec::new(),
            cross_rules: Vec::new(),
        }
    }

    /// The keys, ordered by path.
    #[must_use]
    pub fn keys(&self) -> &[KeySpec] {
        &self.keys
    }

    /// The key of `table` named `key`, if the registry has it.
    pub(crate) fn key(&self, table: &str, key: &str) -> Option<&KeySpec> {
        self.keys
            .iter()
            .find(|spec| spec.path.table() == table && spec.path.key() == key)
    }

    /// Whether a key of the registry is in `table`.
    pub(crate) fn has_table(&self, table: &str) -> bool {
        self.keys.iter().any(|spec| spec.path.table() == table)
    }

    /// The cross rules, in their order.
    pub(crate) fn cross_rules(&self) -> &[CrossRule] {
        &self.cross_rules
    }
}
