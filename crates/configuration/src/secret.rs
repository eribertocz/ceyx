//! Secrets: their references in the file and their reading (CFG-1.4, ADM-2.1), and the forms
//! of those of 0.2.0 and 0.3.0 (`form`, CFG-2.14, CFG-3.23, CFG-3.24, CFG-3.25).

mod der;
mod form;
mod pem;

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use crate::configuration::Configuration;
use crate::finding::{ConfigurationCode, ConfigurationRefusal, Finding};
use crate::key::KeyPath;
use crate::kind::Value;

/// Where a secret is read from: `{ file = "<path>" }` or `{ env = "<NAME>" }` (CFG-1.4).
/// It is never the secret itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretReference(Reference);

/// The two forms of a reference, each already checked.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Reference {
    /// A file, by its non-empty path.
    File(PathBuf),
    /// An environment variable, by its name `[A-Z_][A-Z0-9_]*`.
    Variable(String),
}

impl SecretReference {
    /// The reference to the file at `path`, or `None` when `path` is empty.
    ///
    /// ```
    /// use ceyx_configuration::SecretReference;
    ///
    /// assert!(SecretReference::file("/run/ceyx/key.pem").is_some());
    /// assert_eq!(SecretReference::file(""), None);
    /// ```
    #[must_use]
    pub fn file(path: &str) -> Option<Self> {
        (!path.is_empty()).then(|| Self(Reference::File(PathBuf::from(path))))
    }

    /// The reference to the environment variable `name`, or `None` when `name` is not
    /// `[A-Z_][A-Z0-9_]*`.
    ///
    /// ```
    /// use ceyx_configuration::SecretReference;
    ///
    /// assert!(SecretReference::variable("CEYX_KEY").is_some());
    /// assert_eq!(SecretReference::variable("ceyx-key"), None);
    /// ```
    #[must_use]
    pub fn variable(name: &str) -> Option<Self> {
        let mut characters = name.chars();
        let first_valid = characters
            .next()
            .is_some_and(|first| first.is_ascii_uppercase() || first == '_');
        let rest_valid = characters
            .all(|rest| rest.is_ascii_uppercase() || rest.is_ascii_digit() || rest == '_');
        (first_valid && rest_valid).then(|| Self(Reference::Variable(name.to_owned())))
    }

    /// The path of the file, when the reference is `{ file = … }`.
    ///
    /// ```
    /// use std::path::Path;
    ///
    /// use ceyx_configuration::SecretReference;
    ///
    /// let file = SecretReference::file("/run/ceyx/key.pem").unwrap();
    /// assert_eq!(file.file_path(), Some(Path::new("/run/ceyx/key.pem")));
    /// assert_eq!(SecretReference::variable("CEYX_KEY").unwrap().file_path(), None);
    /// ```
    #[must_use]
    pub fn file_path(&self) -> Option<&Path> {
        match &self.0 {
            Reference::File(path) => Some(path),
            Reference::Variable(_) => None,
        }
    }

    /// The name of the variable, when the reference is `{ env = … }`.
    ///
    /// ```
    /// use ceyx_configuration::SecretReference;
    ///
    /// let variable = SecretReference::variable("CEYX_KEY").unwrap();
    /// assert_eq!(variable.variable_name(), Some("CEYX_KEY"));
    /// assert_eq!(SecretReference::file("/run/ceyx/key.pem").unwrap().variable_name(), None);
    /// ```
    #[must_use]
    pub fn variable_name(&self) -> Option<&str> {
        match &self.0 {
            Reference::File(_) => None,
            Reference::Variable(name) => Some(name),
        }
    }

    /// The bytes of the secret read from `source`, or `None` when they cannot be read.
    fn read(&self, source: &dyn SecretSource) -> Option<Vec<u8>> {
        match &self.0 {
            Reference::File(path) => source.read_file(path),
            Reference::Variable(name) => source.read_variable(name).map(String::into_bytes),
        }
    }
}

/// Where secrets are read from. [`SystemSecretSource`] reads the files and variables of the
/// system.
pub trait SecretSource {
    /// The bytes of the file at `path`, or `None` when it cannot be read.
    fn read_file(&self, path: &Path) -> Option<Vec<u8>>;

    /// The value of the environment variable `name`, or `None` when it is not set or is not
    /// valid Unicode.
    fn read_variable(&self, name: &str) -> Option<String>;
}

/// The secrets of the system: its files and its environment variables.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemSecretSource;

impl SecretSource for SystemSecretSource {
    fn read_file(&self, path: &Path) -> Option<Vec<u8>> {
        std::fs::read(path).ok()
    }

    fn read_variable(&self, name: &str) -> Option<String> {
        std::env::var(name).ok()
    }
}

/// The bytes of one secret. It is never printed: its `Debug` writes `SecretValue(..)` and it
/// has no `Display` (ENG-3.10).
pub struct SecretValue(Vec<u8>);

impl SecretValue {
    /// The bytes of the secret: the only way to read it.
    ///
    /// ```
    /// use std::path::Path;
    ///
    /// use ceyx_configuration::{
    ///     KeyDefault, KeyPath, KeySpec, Registry, SecretSource, ValueKind, read, read_secrets,
    /// };
    ///
    /// /// Every variable holds its own name, and no file can be read.
    /// struct Names;
    ///
    /// impl SecretSource for Names {
    ///     fn read_file(&self, _: &Path) -> Option<Vec<u8>> {
    ///         None
    ///     }
    ///
    ///     fn read_variable(&self, name: &str) -> Option<String> {
    ///         Some(name.to_owned())
    ///     }
    /// }
    ///
    /// let path = KeyPath::parse("example.key").unwrap();
    /// let kind = ValueKind::Secret;
    /// let key = KeySpec { path: path.clone(), kind, default: KeyDefault::Required };
    /// let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// let configuration = read("[example]\nkey = { env = 'KEY' }\n", &registry).unwrap();
    /// let secrets = read_secrets(&configuration, &Names).unwrap();
    /// let secret = secrets.get(&path).unwrap();
    /// assert_eq!(secret.expose(), b"KEY");
    /// assert_eq!(format!("{secret:?}"), "SecretValue(..)");
    /// ```
    #[must_use]
    pub fn expose(&self) -> &[u8] {
        &self.0
    }
}

impl fmt::Debug for SecretValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SecretValue(..)")
    }
}

/// The secrets of a configuration, by the key that references them.
#[derive(Debug, Default)]
pub struct Secrets {
    /// The secret of each key that holds one.
    single: BTreeMap<KeyPath, SecretValue>,
    /// The secrets of each key that holds a list of them, in its order (CFG-3.24).
    lists: BTreeMap<KeyPath, Vec<SecretValue>>,
}

impl Secrets {
    /// The secret of the key `path`, when the configuration references one there.
    ///
    /// ```
    /// use std::path::Path;
    ///
    /// use ceyx_configuration::{
    ///     KeyDefault, KeyPath, KeySpec, Registry, SecretSource, ValueKind, read, read_secrets,
    /// };
    ///
    /// /// Every variable holds its own name, and no file can be read.
    /// struct Names;
    ///
    /// impl SecretSource for Names {
    ///     fn read_file(&self, _: &Path) -> Option<Vec<u8>> {
    ///         None
    ///     }
    ///
    ///     fn read_variable(&self, name: &str) -> Option<String> {
    ///         Some(name.to_owned())
    ///     }
    /// }
    ///
    /// let path = KeyPath::parse("example.key").unwrap();
    /// let kind = ValueKind::Secret;
    /// let key = KeySpec { path: path.clone(), kind, default: KeyDefault::Required };
    /// let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// let configuration = read("[example]\nkey = { env = 'KEY' }\n", &registry).unwrap();
    /// let secrets = read_secrets(&configuration, &Names).unwrap();
    /// assert_eq!(secrets.get(&path).unwrap().expose(), b"KEY");
    /// assert!(secrets.get(&KeyPath::parse("example.other").unwrap()).is_none());
    /// ```
    #[must_use]
    pub fn get(&self, path: &KeyPath) -> Option<&SecretValue> {
        self.single.get(path)
    }

    /// The secrets of the list of the key `path`, in its order, when the configuration
    /// references a list of them there (`keys.sessions`, CFG-3.24).
    ///
    /// ```
    /// use std::path::Path;
    ///
    /// use ceyx_configuration::{
    ///     KeyDefault, KeyPath, KeySpec, Registry, SecretSource, ValueKind, read, read_secrets,
    /// };
    ///
    /// /// Every variable holds its own name, and no file can be read.
    /// struct Names;
    ///
    /// impl SecretSource for Names {
    ///     fn read_file(&self, _: &Path) -> Option<Vec<u8>> {
    ///         None
    ///     }
    ///
    ///     fn read_variable(&self, name: &str) -> Option<String> {
    ///         Some(name.to_owned())
    ///     }
    /// }
    ///
    /// let path = KeyPath::parse("example.key").unwrap();
    /// let kind = ValueKind::List { item: Box::new(ValueKind::Secret), least: 1, most: 2 };
    /// let key = KeySpec { path: path.clone(), kind, default: KeyDefault::Required };
    /// let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// let file = "[example]\nkey = [{ env = 'NEW' }, { env = 'OLD' }]\n";
    /// let secrets = read_secrets(&read(file, &registry).unwrap(), &Names).unwrap();
    /// let list: Vec<&[u8]> = secrets.list(&path).unwrap().iter().map(|one| one.expose()).collect();
    /// assert_eq!(list, [b"NEW", b"OLD"]);
    /// ```
    #[must_use]
    pub fn list(&self, path: &KeyPath) -> Option<&[SecretValue]> {
        self.lists.get(path).map(Vec::as_slice)
    }
}

/// Reads every secret the configuration references, from `source`, the items of a list of
/// secrets included. A file that cannot be read or a variable that is not set or is not valid
/// Unicode is a finding `CYX_ADM_SECRET_UNREADABLE` at its key or item; all of them are
/// reported (ADM-2.1). A value keeps its exact bytes except one final `\n` or `\r\n`, which
/// is removed. A secret read whose key gives it a form and that fails it is a finding
/// `CYX_ADM_CONFIG_INVALID` at its key or item, with `accepted` empty (CFG-2.14, CFG-3.23,
/// CFG-3.24, CFG-3.25).
///
/// ```
/// use std::path::Path;
///
/// use ceyx_configuration::{
///     KeyDefault, KeyPath, KeySpec, Registry, SecretSource, ValueKind, read, read_secrets,
/// };
///
/// /// Every variable holds its own name, and no file can be read.
/// struct Names;
///
/// impl SecretSource for Names {
///     fn read_file(&self, _: &Path) -> Option<Vec<u8>> {
///         None
///     }
///
///     fn read_variable(&self, name: &str) -> Option<String> {
///         Some(name.to_owned())
///     }
/// }
///
/// let path = KeyPath::parse("example.key").unwrap();
/// let kind = ValueKind::Secret;
/// let key = KeySpec { path: path.clone(), kind, default: KeyDefault::Required };
/// let registry = Registry::new(vec![key], Vec::new()).unwrap();
/// let configuration = read("[example]\nkey = { env = 'KEY' }\n", &registry).unwrap();
/// let secrets = read_secrets(&configuration, &Names).unwrap();
/// assert_eq!(secrets.get(&path).unwrap().expose(), b"KEY");
/// let configuration = read("[example]\nkey = { file = '/key.pem' }\n", &registry).unwrap();
/// let refusal = read_secrets(&configuration, &Names).unwrap_err();
/// assert_eq!(refusal.findings()[0].code().as_str(), "CYX_ADM_SECRET_UNREADABLE");
/// assert_eq!(refusal.findings()[0].place(), "/example/key");
/// ```
///
/// # Errors
///
/// The refusal holding every secret that cannot be read and every one that fails its form.
pub fn read_secrets(
    configuration: &Configuration,
    source: &dyn SecretSource,
) -> Result<Secrets, ConfigurationRefusal> {
    let mut secrets = Secrets::default();
    let mut findings = Vec::new();
    for (path, value) in configuration.values() {
        match value {
            Value::Secret(reference) => {
                if let Some(secret) = read_one(reference, source, path.pointer(), &mut findings) {
                    findings.extend(form::secret_finding(path, secret.expose()));
                    secrets.single.insert(path.clone(), secret);
                }
            }
            Value::List(items) => {
                let read: Vec<SecretValue> = items
                    .iter()
                    .enumerate()
                    .filter_map(|(index, item)| match item {
                        Value::Secret(reference) => {
                            let place = format!("{}/{index}", path.pointer());
                            read_one(reference, source, place, &mut findings)
                        }
                        _ => None,
                    })
                    .collect();
                if read.is_empty() || read.len() != items.len() {
                    continue;
                }
                let values: Vec<&[u8]> = read.iter().map(SecretValue::expose).collect();
                findings.extend(form::list_findings(path, &values));
                secrets.lists.insert(path.clone(), read);
            }
            _ => {}
        }
    }
    match ConfigurationRefusal::from_findings(findings) {
        Some(refusal) => Err(refusal),
        None => Ok(secrets),
    }
}

/// The secret of `reference` read from `source`, or `None` after adding to `findings` the
/// finding `CYX_ADM_SECRET_UNREADABLE` at `place`.
fn read_one(
    reference: &SecretReference,
    source: &dyn SecretSource,
    place: String,
    findings: &mut Vec<Finding>,
) -> Option<SecretValue> {
    let bytes = reference.read(source);
    if bytes.is_none() {
        findings.push(Finding::new(
            ConfigurationCode::SecretUnreadable,
            place,
            Vec::new(),
        ));
    }
    bytes.map(|bytes| SecretValue(without_final_line_end(bytes)))
}

/// `bytes` without one final `\r\n` or `\n`.
fn without_final_line_end(mut bytes: Vec<u8>) -> Vec<u8> {
    if bytes.ends_with(b"\r\n") {
        bytes.truncate(bytes.len().saturating_sub(2));
    } else if bytes.ends_with(b"\n") {
        bytes.truncate(bytes.len().saturating_sub(1));
    }
    bytes
}
