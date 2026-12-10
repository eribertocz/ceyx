//! Secrets: their references in the file and their reading (CFG-1.4, ADM-2.1).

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
    #[must_use]
    pub fn file(path: &str) -> Option<Self> {
        (!path.is_empty()).then(|| Self(Reference::File(PathBuf::from(path))))
    }

    /// The reference to the environment variable `name`, or `None` when `name` is not
    /// `[A-Z_][A-Z0-9_]*`.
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
    #[must_use]
    pub fn file_path(&self) -> Option<&Path> {
        match &self.0 {
            Reference::File(path) => Some(path),
            Reference::Variable(_) => None,
        }
    }

    /// The name of the variable, when the reference is `{ env = … }`.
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
pub struct Secrets(BTreeMap<KeyPath, SecretValue>);

impl Secrets {
    /// The secret of the key `path`, when the configuration references one there.
    #[must_use]
    pub fn get(&self, path: &KeyPath) -> Option<&SecretValue> {
        self.0.get(path)
    }
}

/// Reads every secret the configuration references, from `source`. A file that cannot be
/// read or a variable that is not set or is not valid Unicode is a finding
/// `CYX_ADM_SECRET_UNREADABLE` at its key; all of them are reported (ADM-2.1). A value keeps
/// its exact bytes except one final `\n` or `\r\n`, which is removed.
///
/// # Errors
///
/// The refusal holding every secret that cannot be read.
pub fn read_secrets(
    configuration: &Configuration,
    source: &dyn SecretSource,
) -> Result<Secrets, ConfigurationRefusal> {
    let mut secrets = BTreeMap::new();
    let mut findings = Vec::new();
    for (path, value) in configuration.values() {
        let Value::Secret(reference) = value else {
            continue;
        };
        match reference.read(source) {
            Some(bytes) => {
                secrets.insert(path.clone(), SecretValue(without_final_line_end(bytes)));
            }
            None => findings.push(Finding::new(
                ConfigurationCode::SecretUnreadable,
                path.pointer(),
                Vec::new(),
            )),
        }
    }
    match ConfigurationRefusal::from_findings(findings) {
        Some(refusal) => Err(refusal),
        None => Ok(Secrets(secrets)),
    }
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
