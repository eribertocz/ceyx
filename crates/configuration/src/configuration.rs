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
    ///
    /// ```
    /// use ceyx_configuration::{KeyPath, Registry, read};
    ///
    /// let file = "[storage]\nendpoint = 'https://s3.example.com'\nbucket = 'ceyx'\n";
    /// let configuration = read(file, &Registry::installation()).unwrap();
    /// let written = |key| configuration.is_written(&KeyPath::parse(key).unwrap());
    /// assert!(written("storage.bucket"));
    /// // The region has its default.
    /// assert!(!written("storage.region"));
    /// ```
    #[must_use]
    pub fn is_written(&self, path: &KeyPath) -> bool {
        self.written.contains(path)
    }

    /// Whether the file wrote a key of `table`.
    ///
    /// ```
    /// use ceyx_configuration::{Registry, read};
    ///
    /// let file = "[storage]\nendpoint = 'https://s3.example.com'\nbucket = 'ceyx'\n";
    /// let configuration = read(file, &Registry::installation()).unwrap();
    /// assert!(configuration.is_table_written("storage"));
    /// assert!(!configuration.is_table_written("observability"));
    /// ```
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
    ///
    /// ```
    /// use ceyx_configuration::{Registry, read};
    ///
    /// let file = "[storage]\nendpoint = 'https://s3.example.com'\nbucket = 'ceyx'\n";
    /// let configuration = read(file, &Registry::installation()).unwrap();
    /// let (first, _) = configuration.values().next().unwrap();
    /// assert_eq!(first.as_str(), "observability.logs");
    /// ```
    pub fn values(&self) -> impl Iterator<Item = (&KeyPath, &Value)> {
        self.values.iter()
    }

    /// The value of the key `path`, if it has one.
    ///
    /// ```
    /// use ceyx_configuration::{KeyPath, Registry, Value, read};
    ///
    /// let file = "[storage]\nendpoint = 'https://s3.example.com'\nbucket = 'ceyx'\n";
    /// let configuration = read(file, &Registry::installation()).unwrap();
    /// let bucket = KeyPath::parse("storage.bucket").unwrap();
    /// assert_eq!(configuration.value(&bucket), Some(&Value::Text("ceyx".to_owned())));
    /// let folder = KeyPath::parse("storage.folder").unwrap();
    /// assert_eq!(configuration.value(&folder), None);
    /// ```
    #[must_use]
    pub fn value(&self, path: &KeyPath) -> Option<&Value> {
        self.values.get(path)
    }

    /// The boolean of the key `path`, if it has one of that kind.
    ///
    /// ```
    /// use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, ValueKind, read};
    ///
    /// let path = KeyPath::parse("example.key").unwrap();
    /// let kind = ValueKind::Boolean;
    /// let key = KeySpec { path: path.clone(), kind, default: KeyDefault::Required };
    /// let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// let configuration = read("[example]\nkey = true\n", &registry).unwrap();
    /// assert_eq!(configuration.boolean(&path), Some(true));
    /// assert_eq!(configuration.integer(&path), None);
    /// ```
    #[must_use]
    pub fn boolean(&self, path: &KeyPath) -> Option<bool> {
        match self.value(path)? {
            Value::Boolean(value) => Some(*value),
            _ => None,
        }
    }

    /// The integer of the key `path`, if it has one of that kind.
    ///
    /// ```
    /// use ceyx_configuration::{KeyPath, Registry, read};
    ///
    /// let file = "[storage]\nendpoint = 'https://s3.example.com'\nbucket = 'ceyx'\n";
    /// let configuration = read(file, &Registry::installation()).unwrap();
    /// let snapshot_records = KeyPath::parse("storage.snapshot_records").unwrap();
    /// assert_eq!(configuration.integer(&snapshot_records), Some(5_000));
    /// ```
    #[must_use]
    pub fn integer(&self, path: &KeyPath) -> Option<i64> {
        match self.value(path)? {
            Value::Integer(value) => Some(*value),
            _ => None,
        }
    }

    /// The text of the key `path`, if it has one of that kind.
    ///
    /// ```
    /// use ceyx_configuration::{KeyPath, Registry, read};
    ///
    /// let file = "[storage]\nendpoint = 'https://s3.example.com'\nbucket = 'ceyx'\n";
    /// let configuration = read(file, &Registry::installation()).unwrap();
    /// let bucket = KeyPath::parse("storage.bucket").unwrap();
    /// assert_eq!(configuration.text(&bucket), Some("ceyx"));
    /// ```
    #[must_use]
    pub fn text(&self, path: &KeyPath) -> Option<&str> {
        match self.value(path)? {
            Value::Text(value) => Some(value),
            _ => None,
        }
    }

    /// The duration of the key `path`, if it has one of that kind.
    ///
    /// ```
    /// use ceyx_configuration::{KeyPath, Registry, read};
    ///
    /// let file = "[storage]\nendpoint = 'https://s3.example.com'\nbucket = 'ceyx'\n";
    /// let configuration = read(file, &Registry::installation()).unwrap();
    /// let fail_closed = KeyPath::parse("storage.fail_closed").unwrap();
    /// assert_eq!(configuration.duration(&fail_closed).unwrap().as_milliseconds(), 10_000);
    /// ```
    #[must_use]
    pub fn duration(&self, path: &KeyPath) -> Option<&Duration> {
        match self.value(path)? {
            Value::Duration(value) => Some(value),
            _ => None,
        }
    }

    /// The size of the key `path`, if it has one of that kind.
    ///
    /// ```
    /// use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, Size, ValueKind, read};
    ///
    /// let path = KeyPath::parse("example.key").unwrap();
    /// let kind = {
    ///     let size = |text| Size::parse(text).unwrap();
    ///     ValueKind::Size { least: size("1KiB"), most: size("1GiB") }
    /// };
    /// let key = KeySpec { path: path.clone(), kind, default: KeyDefault::Required };
    /// let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// let configuration = read("[example]\nkey = '2MiB'\n", &registry).unwrap();
    /// assert_eq!(configuration.size(&path).unwrap().as_bytes(), 2_097_152);
    /// ```
    #[must_use]
    pub fn size(&self, path: &KeyPath) -> Option<&Size> {
        match self.value(path)? {
            Value::Size(value) => Some(value),
            _ => None,
        }
    }

    /// The word chosen for the key `path`, if it has one of that kind.
    ///
    /// ```
    /// use ceyx_configuration::{KeyPath, Registry, read};
    ///
    /// let file = "[storage]\nendpoint = 'https://s3.example.com'\nbucket = 'ceyx'\n";
    /// let configuration = read(file, &Registry::installation()).unwrap();
    /// let addressing = KeyPath::parse("storage.addressing").unwrap();
    /// assert_eq!(configuration.choice(&addressing), Some("path"));
    /// ```
    #[must_use]
    pub fn choice(&self, path: &KeyPath) -> Option<&'static str> {
        match self.value(path)? {
            Value::Choice(value) => Some(value),
            _ => None,
        }
    }

    /// The items of the list of the key `path`, if it has one of that kind.
    ///
    /// ```
    /// use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, Value, ValueKind, read};
    ///
    /// let path = KeyPath::parse("example.key").unwrap();
    /// let kind = ValueKind::List { item: Box::new(ValueKind::Boolean), least: 1, most: 4 };
    /// let key = KeySpec { path: path.clone(), kind, default: KeyDefault::Required };
    /// let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// let configuration = read("[example]\nkey = [true, false]\n", &registry).unwrap();
    /// let items = configuration.list(&path).unwrap();
    /// assert_eq!(items, [Value::Boolean(true), Value::Boolean(false)]);
    /// ```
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
    ///
    /// ```
    /// use ceyx_configuration::{
    ///     KeyDefault, KeyPath, KeySpec, Registry, SecretReference, ValueKind, read,
    /// };
    ///
    /// let path = KeyPath::parse("example.key").unwrap();
    /// let kind = ValueKind::Secret;
    /// let key = KeySpec { path: path.clone(), kind, default: KeyDefault::Required };
    /// let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// let configuration = read("[example]\nkey = { env = 'EXAMPLE_KEY' }\n", &registry).unwrap();
    /// assert_eq!(configuration.secret(&path), SecretReference::variable("EXAMPLE_KEY").as_ref());
    /// ```
    #[must_use]
    pub fn secret(&self, path: &KeyPath) -> Option<&SecretReference> {
        match self.value(path)? {
            Value::Secret(reference) => Some(reference),
            _ => None,
        }
    }

    /// The path of the key `path`, if it has one of that kind.
    ///
    /// ```
    /// use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, ValueKind, read};
    ///
    /// let path = KeyPath::parse("example.key").unwrap();
    /// let key = KeySpec { path: path.clone(), kind: ValueKind::Path, default: KeyDefault::Required };
    /// let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// let folder = std::env::temp_dir();
    /// let file = format!("[example]\nkey = '{}'\n", folder.display());
    /// assert_eq!(read(&file, &registry).unwrap().path(&path), Some(folder.as_path()));
    /// ```
    #[must_use]
    pub fn path(&self, path: &KeyPath) -> Option<&Path> {
        match self.value(path)? {
            Value::Path(value) => Some(value),
            _ => None,
        }
    }

    /// The address of the key `path`, if it has one of that kind.
    ///
    /// ```
    /// use ceyx_configuration::{KeyPath, Registry, read};
    ///
    /// let file = "[storage]\nendpoint = 'https://s3.example.com'\nbucket = 'ceyx'\n";
    /// let configuration = read(file, &Registry::installation()).unwrap();
    /// let endpoint = KeyPath::parse("storage.endpoint").unwrap();
    /// assert_eq!(configuration.address(&endpoint), Some("https://s3.example.com"));
    /// ```
    #[must_use]
    pub fn address(&self, path: &KeyPath) -> Option<&str> {
        match self.value(path)? {
            Value::Address(value) => Some(value),
            _ => None,
        }
    }

    /// The destination of the key `path`, if it has one of that kind.
    ///
    /// ```
    /// use ceyx_configuration::{Destination, KeyPath, Registry, read};
    ///
    /// let file = "[storage]\nendpoint = 'https://s3.example.com'\nbucket = 'ceyx'\n";
    /// let configuration = read(file, &Registry::installation()).unwrap();
    /// let logs = KeyPath::parse("observability.logs").unwrap();
    /// assert_eq!(configuration.destination(&logs), Some(&Destination::StandardOutput));
    /// ```
    #[must_use]
    pub fn destination(&self, path: &KeyPath) -> Option<&Destination> {
        match self.value(path)? {
            Value::Destination(value) => Some(value),
            _ => None,
        }
    }

    /// The credentials of the key `path`, if it has one of that kind.
    ///
    /// ```
    /// use ceyx_configuration::{Credentials, KeyPath, Registry, read};
    ///
    /// let file = "[storage]\nendpoint = 'https://s3.example.com'\nbucket = 'ceyx'\n";
    /// let configuration = read(file, &Registry::installation()).unwrap();
    /// let credentials = KeyPath::parse("storage.credentials").unwrap();
    /// assert_eq!(configuration.credentials(&credentials), Some(&Credentials::Environment));
    /// ```
    #[must_use]
    pub fn credentials(&self, path: &KeyPath) -> Option<&Credentials> {
        match self.value(path)? {
            Value::Credentials(value) => Some(value),
            _ => None,
        }
    }
}
