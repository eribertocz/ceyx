//! Secrets: their references in the file and their reading (CFG-1.4, ADM-2.1), and the forms
//! of those of 0.2.0 to 0.4.0 (`form`, CFG-2.14, CFG-3.23, CFG-3.24, CFG-3.25, REL-3.6); and the
//! trusted authorities (`authorities`, REL-3.3).

mod authorities;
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

pub use authorities::{TrustedAuthorities, read_trusted_authorities};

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

/// How Ceyx proves itself to the identity provider of an issuer entry (REL-3.4, SGN-2.3).
#[derive(Debug)]
pub enum ClientProofSecret {
    /// The client secret (CFG-3.2).
    Secret(SecretValue),
    /// The client key: one PKCS #8 `PRIVATE KEY` block (CFG-3.25).
    Key(SecretValue),
}

/// The secrets of a configuration, by the key that references them.
#[derive(Debug, Default)]
pub struct Secrets {
    /// The secret of each key that holds one.
    single: BTreeMap<KeyPath, SecretValue>,
    /// The secrets of each key that holds a list of them, in its order (CFG-3.24).
    lists: BTreeMap<KeyPath, Vec<SecretValue>>,
    /// The proof of each issuer entry, by its index (REL-3.4).
    client_proofs: BTreeMap<usize, ClientProofSecret>,
    /// The trusted authorities (REL-3.3).
    trusted_authorities: TrustedAuthorities,
}

impl Secrets {
    /// The secret of the key `path`, when the configuration references one there.
    #[must_use]
    pub fn get(&self, path: &KeyPath) -> Option<&SecretValue> {
        self.single.get(path)
    }

    /// The secrets of the list of the key `path`, in its order, when the configuration
    /// references a list of them there (`keys.sessions`, CFG-3.24).
    #[must_use]
    pub fn list(&self, path: &KeyPath) -> Option<&[SecretValue]> {
        self.lists.get(path).map(Vec::as_slice)
    }

    /// The proof of the issuer entry `index` of `identity.issuers`, from 0 (REL-3.4).
    ///
    /// ```
    /// assert!(ceyx_configuration::Secrets::default().client_proof(0).is_none());
    /// ```
    #[must_use]
    pub fn client_proof(&self, index: usize) -> Option<&ClientProofSecret> {
        self.client_proofs.get(&index)
    }

    /// The authorities Ceyx trusts besides those of the platform (REL-3.3): none when the
    /// configuration names none.
    ///
    /// ```
    /// let secrets = ceyx_configuration::Secrets::default();
    /// assert_eq!(secrets.trusted_authorities().certificates().count(), 0);
    /// ```
    #[must_use]
    pub const fn trusted_authorities(&self) -> &TrustedAuthorities {
        &self.trusted_authorities
    }
}

/// Reads every secret the configuration references, from `source`: the items of a list of
/// secrets, the proof of each issuer entry (REL-3.4) and the trusted authorities (REL-3.3)
/// included. A file that cannot be read or a variable that is not set or is not valid Unicode is
/// a finding `CYX_ADM_SECRET_UNREADABLE` at its key or item; all of them are reported (ADM-2.1).
/// A value keeps its exact bytes except one final `\n` or `\r\n`, which is removed. A secret read
/// whose key gives it a form and that fails it is a finding `CYX_ADM_CONFIG_INVALID` at its key
/// or item, with `accepted` empty (CFG-2.14, CFG-3.23, CFG-3.24, CFG-3.25, REL-3.6).
///
/// # Errors
///
/// The refusal holding every secret that cannot be read and every one that fails its form.
pub fn read_secrets(
    configuration: &Configuration,
    source: &dyn SecretSource,
) -> Result<Secrets, ConfigurationRefusal> {
    let mut reading = Reading {
        source,
        secrets: Secrets::default(),
        findings: Vec::new(),
    };
    for (path, value) in configuration.values() {
        match value {
            Value::Secret(reference) => reading.single(path, reference),
            Value::List(items) => {
                reading.list(path, items);
                reading.client_proofs(path, items);
            }
            _ => {}
        }
    }
    match read_trusted_authorities(configuration, source) {
        Ok(trusted) => reading.secrets.trusted_authorities = trusted,
        Err(refusal) => reading.findings.extend_from_slice(refusal.findings()),
    }
    match ConfigurationRefusal::from_findings(reading.findings) {
        Some(refusal) => Err(refusal),
        None => Ok(reading.secrets),
    }
}

/// The secrets read so far, and what is wrong with the others.
struct Reading<'a> {
    /// Where they are read from.
    source: &'a dyn SecretSource,
    /// The secrets read.
    secrets: Secrets,
    /// The findings.
    findings: Vec<Finding>,
}

impl Reading<'_> {
    /// Reads the secret of the key `path`.
    fn single(&mut self, path: &KeyPath, reference: &SecretReference) {
        if let Some(secret) = self.read(reference, path.pointer()) {
            self.findings
                .extend(form::secret_finding(path, secret.expose()));
            self.secrets.single.insert(path.clone(), secret);
        }
    }

    /// Reads the secrets among the items `items` of the list `path`, which are all of them or
    /// none; the list is kept when every one was read.
    fn list(&mut self, path: &KeyPath, items: &[Value]) {
        let read: Vec<SecretValue> = items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| match item {
                Value::Secret(reference) => {
                    self.read(reference, format!("{}/{index}", path.pointer()))
                }
                _ => None,
            })
            .collect();
        if read.is_empty() || read.len() != items.len() {
            return;
        }
        let values: Vec<&[u8]> = read.iter().map(SecretValue::expose).collect();
        self.findings.extend(form::list_findings(path, &values));
        self.secrets.lists.insert(path.clone(), read);
    }

    /// Reads the proof of each issuer entry among the items `items` of the list `path`.
    fn client_proofs(&mut self, path: &KeyPath, items: &[Value]) {
        for (index, item) in items.iter().enumerate() {
            let Value::IssuerEntry(entry) = item else {
                continue;
            };
            let place = |key: &str| format!("{}/{index}/{key}", path.pointer());
            let secret = entry
                .client_secret()
                .and_then(|reference| self.read(reference, place("client_secret")))
                .map(ClientProofSecret::Secret);
            let key = entry
                .client_key()
                .and_then(|reference| self.read(reference, place("client_key")));
            if let Some(key) = &key {
                let finding = form::client_key_finding(place("client_key"), key.expose());
                self.findings.extend(finding);
            }
            if let Some(proof) = key.map(ClientProofSecret::Key).or(secret) {
                self.secrets.client_proofs.insert(index, proof);
            }
        }
    }

    /// The secret of `reference`, or `None` after adding the finding
    /// `CYX_ADM_SECRET_UNREADABLE` at `place`.
    fn read(&mut self, reference: &SecretReference, place: String) -> Option<SecretValue> {
        let bytes = reference.read(self.source);
        if bytes.is_none() {
            let code = ConfigurationCode::SecretUnreadable;
            self.findings.push(Finding::new(code, place, Vec::new()));
        }
        bytes.map(|bytes| SecretValue(without_final_line_end(bytes)))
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
