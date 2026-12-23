//! The reading of every secret a configuration references: the step `secrets` (ADM-2.3).

use super::{
    ClientProofSecret, SecretReference, SecretSource, SecretValue, Secrets, form,
    read_trusted_authorities, without_final_line_end,
};
use crate::configuration::Configuration;
use crate::finding::{ConfigurationCode, ConfigurationRefusal, Finding};
use crate::key::KeyPath;
use crate::kind::Value;

/// Reads every secret the configuration references, from `source`: the items of a list of
/// secrets, the proof of each issuer entry (REL-3.4) and the trusted authorities (REL-3.3)
/// included. A file that cannot be read or a variable that is not set or is not valid Unicode is
/// a finding `CYX_ADM_SECRET_UNREADABLE` at its key or item; all of them are reported (ADM-2.1).
/// A value keeps its exact bytes except one final `\n` or `\r\n`, which is removed. A secret read
/// whose key gives it a form and that fails it is a finding `CYX_ADM_CONFIG_INVALID` at its key
/// or item, with `accepted` empty (CFG-2.14, CFG-3.23, CFG-3.24, CFG-3.25, REL-3.6).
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
