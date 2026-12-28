//! The registry of keys: the closed list of keys a configuration may hold (CFG-1.2).

use std::collections::BTreeSet;

use ceyx_contracts::document::SafeInteger;

use crate::check::check_value;
use crate::configuration::Configuration;
use crate::effective::to_toml;
use crate::finding::Finding;
use crate::key::KeyPath;
use crate::kind::{KeyDefault, KeySpec, Value, ValueKind};

/// A rule over several keys, checked only when every single key is valid: the findings it
/// returns, none when the configuration follows it.
pub type CrossRule = fn(&Configuration) -> Vec<Finding>;

/// A rule that completes a configuration that follows every cross rule: it gives a key the
/// value it takes or takes it away (CFG-1.8).
pub(crate) type Completion = fn(&mut Configuration);

/// A registry Ceyx cannot build: a programming error of Ceyx, returned as a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryError {
    /// Two keys have this path.
    RepeatedPath(KeyPath),
    /// The default of this key is not a valid value of its own kind.
    DefaultOutOfBounds(KeyPath),
    /// A bound of this key is an integer the schema cannot write: it is not from −(2^53 − 1)
    /// to 2^53 − 1 (CON-1.9).
    BoundOutsideSchema(KeyPath),
}

/// A key of the version before that left the registry: refused as an unknown key, naming the
/// keys that replace it (REL-3.9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LeavingKey {
    /// The key that left.
    pub(crate) path: KeyPath,
    /// The JSON Pointers of the keys that replace it: what its finding accepts.
    pub(crate) replaced_by: Vec<String>,
}

/// The closed list of keys a configuration may hold, and its cross rules (CFG-1.2).
#[derive(Clone, Debug)]
pub struct Registry {
    /// The keys, ordered by path.
    keys: Vec<KeySpec>,
    /// The cross rules, in their order.
    cross_rules: Vec<CrossRule>,
    /// The rules that complete a configuration, in their order.
    completions: Vec<Completion>,
    /// The tables the file must hold, by a cross rule, in byte order.
    required_tables: Vec<&'static str>,
    /// The keys of the version before that left (REL-3.9).
    leaving: Vec<LeavingKey>,
}

impl Registry {
    /// The registry of `keys` and `cross_rules`, which requires no table.
    ///
    /// ```
    /// use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, RegistryError, ValueKind};
    ///
    /// let path = KeyPath::parse("example.key").unwrap();
    /// let key = KeySpec { path: path.clone(), kind: ValueKind::Boolean, default: KeyDefault::Optional };
    /// assert!(Registry::new(vec![key.clone()], Vec::new()).is_ok());
    /// let repeated = Registry::new(vec![key.clone(), key], Vec::new());
    /// assert_eq!(repeated.unwrap_err(), RegistryError::RepeatedPath(path));
    /// ```
    ///
    /// # Errors
    ///
    /// [`RegistryError`] when a path is repeated, a default is not a valid value of its own
    /// kind or an integer bound is outside what the schema writes.
    pub fn new(mut keys: Vec<KeySpec>, cross_rules: Vec<CrossRule>) -> Result<Self, RegistryError> {
        let mut paths = BTreeSet::new();
        for key in &keys {
            if !paths.insert(&key.path) {
                return Err(RegistryError::RepeatedPath(key.path.clone()));
            }
            if !bounds_fit_schema(&key.kind) {
                return Err(RegistryError::BoundOutsideSchema(key.path.clone()));
            }
            if let KeyDefault::Constant(default) = &key.default
                && !is_left_out_list(default, &key.kind)
                && check_value(&to_toml(default), &key.kind, "").is_err()
            {
                return Err(RegistryError::DefaultOutOfBounds(key.path.clone()));
            }
        }
        keys.sort_by(|first, second| first.path.cmp(&second.path));
        Ok(Self {
            keys,
            cross_rules,
            completions: Vec::new(),
            required_tables: Vec::new(),
            leaving: Vec::new(),
        })
    }

    /// The registry of keys already valid and sorted by path, with its rules and required
    /// tables: the registry of a version of Ceyx, whose validity its tests check.
    pub(crate) const fn of_version(
        keys: Vec<KeySpec>,
        cross_rules: Vec<CrossRule>,
        completions: Vec<Completion>,
        required_tables: Vec<&'static str>,
    ) -> Self {
        Self {
            keys,
            cross_rules,
            completions,
            required_tables,
            leaving: Vec::new(),
        }
    }

    /// The same registry, which tells what replaces each key of `leaving`.
    pub(crate) fn with_leaving(self, leaving: Vec<LeavingKey>) -> Self {
        Self { leaving, ..self }
    }

    /// Takes `keys`, already valid and sorted by path, in place of its own, and `rule` after its
    /// rules: how the registry of a version is made from the one before.
    pub(crate) fn enter(&mut self, keys: Vec<KeySpec>, rule: CrossRule) {
        self.keys = keys;
        self.cross_rules.push(rule);
    }

    /// The keys, ordered by path.
    ///
    /// ```
    /// use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, ValueKind};
    ///
    /// let key = |path| KeySpec {
    ///     path: KeyPath::parse(path).unwrap(),
    ///     kind: ValueKind::Boolean,
    ///     default: KeyDefault::Optional,
    /// };
    /// let registry = Registry::new(vec![key("b.key"), key("a.key")], Vec::new()).unwrap();
    /// assert_eq!(registry.keys(), [key("a.key"), key("b.key")]);
    /// ```
    #[must_use]
    pub fn keys(&self) -> &[KeySpec] {
        &self.keys
    }

    /// The tables the file must hold, in byte order (CFG-1.8, ADM-7.8).
    ///
    /// ```
    /// use ceyx_configuration::Registry;
    ///
    /// assert_eq!(Registry::installation().required_tables(), ["storage"]);
    /// ```
    #[must_use]
    pub fn required_tables(&self) -> &[&'static str] {
        &self.required_tables
    }

    /// The key of `table` named `key`, if the registry has it.
    pub(crate) fn key(&self, table: &str, key: &str) -> Option<&KeySpec> {
        self.keys
            .iter()
            .find(|spec| spec.path.table() == table && spec.path.key() == key)
    }

    /// The key of `table` named `key`, if it left the registry.
    pub(crate) fn leaving(&self, table: &str, key: &str) -> Option<&LeavingKey> {
        self.leaving
            .iter()
            .find(|leaving| leaving.path.table() == table && leaving.path.key() == key)
    }

    /// Whether a key of the registry is in `table`.
    pub(crate) fn has_table(&self, table: &str) -> bool {
        self.keys.iter().any(|spec| spec.path.table() == table)
    }

    /// The cross rules, in their order.
    pub(crate) fn cross_rules(&self) -> &[CrossRule] {
        &self.cross_rules
    }

    /// The rules that complete a configuration, in their order.
    pub(crate) fn completions(&self) -> &[Completion] {
        &self.completions
    }
}

/// Whether `default` is the empty list of a list kind: the default of a list left out, which
/// a list that must have items takes too (CFG-1.7, CFG-3.7).
fn is_left_out_list(default: &Value, kind: &ValueKind) -> bool {
    matches!((default, kind), (Value::List(items), ValueKind::List { .. }) if items.is_empty())
}

/// Whether every integer bound of `kind`, and of its items, is a safe integer (CON-1.9).
fn bounds_fit_schema(kind: &ValueKind) -> bool {
    match kind {
        ValueKind::Integer { least, most } => {
            SafeInteger::new(*least).is_some() && SafeInteger::new(*most).is_some()
        }
        ValueKind::List { item, .. } => bounds_fit_schema(item),
        _ => true,
    }
}
