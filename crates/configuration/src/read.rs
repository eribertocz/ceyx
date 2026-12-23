//! Reading a configuration file and checking it against a registry (CFG-1.1, CFG-1.2,
//! CFG-1.3, ADM-1.5, ADM-2.1).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::check::check_value;
use crate::configuration::Configuration;
use crate::finding::{ConfigurationCode, ConfigurationRefusal, Finding};
use crate::key::{KeyPath, pointer};
use crate::kind::{KeyDefault, Value};
use crate::registry::Registry;

/// Reads the configuration file at `path` and checks it against `registry`, as [`read`].
///
/// ```
/// use std::path::Path;
///
/// use ceyx_configuration::{Registry, read_file};
///
/// let missing = read_file(Path::new("no/such/file.toml"), &Registry::installation());
/// assert_eq!(missing.unwrap_err().findings()[0].place(), "");
/// ```
///
/// # Errors
///
/// One finding `CYX_ADM_CONFIG_INVALID` at `""` when the file cannot be read or is not
/// UTF-8; otherwise the findings of [`read`].
pub fn read_file(path: &Path, registry: &Registry) -> Result<Configuration, ConfigurationRefusal> {
    let bytes = std::fs::read(path).map_err(|_| whole_file_refusal())?;
    let text = String::from_utf8(bytes).map_err(|_| whole_file_refusal())?;
    read(&text, registry)
}

/// Reads the configuration `text` and checks it against `registry`. Secrets are not read.
///
/// ```
/// use ceyx_configuration::{KeyPath, Registry, read};
///
/// let file = "[storage]\nendpoint = 'https://s3.example.com'\nbucket = 'ceyx'\n";
/// let configuration = read(file, &Registry::installation()).unwrap();
/// let bucket = KeyPath::parse("storage.bucket").unwrap();
/// assert_eq!(configuration.text(&bucket), Some("ceyx"));
/// let refusal = read("[storage]\nbuckets = 'ceyx'\n", &Registry::installation()).unwrap_err();
/// assert_eq!(refusal.findings()[0].place(), "/storage/buckets");
/// ```
///
/// # Errors
///
/// One finding `CYX_ADM_CONFIG_INVALID` at `""` when `text` is not valid TOML. Otherwise
/// every problem found, each a finding `CYX_ADM_CONFIG_INVALID` at its place: an unknown
/// table or key, one that left the registry with the keys that replace it (REL-3.9), a value
/// of the wrong type, form or bounds, a missing required key, and, once every single key is
/// valid, the findings of each cross rule, in their order. When there is none,
/// the rules of the registry that complete a configuration give their values (CFG-1.8).
pub fn read(text: &str, registry: &Registry) -> Result<Configuration, ConfigurationRefusal> {
    let file: toml::Table = text.parse().map_err(|_| whole_file_refusal())?;
    let mut single = SingleKeys::default();
    for (table_name, written) in &file {
        match written
            .as_table()
            .filter(|_| registry.has_table(table_name))
        {
            Some(table) => single.check_table(table_name, table, registry),
            None => single.findings.push(unknown(&pointer(&[table_name]))),
        }
    }
    single.add_defaults(registry, &file);
    let SingleKeys {
        values,
        written_keys,
        findings,
        ..
    } = single;
    if let Some(refusal) = ConfigurationRefusal::from_findings(findings) {
        return Err(refusal);
    }
    let mut configuration = Configuration::new(values, written_keys);
    let cross_findings = registry
        .cross_rules()
        .iter()
        .flat_map(|rule| rule(&configuration));
    if let Some(refusal) = ConfigurationRefusal::from_findings(cross_findings.collect()) {
        return Err(refusal);
    }
    for completion in registry.completions() {
        completion(&mut configuration);
    }
    Ok(configuration)
}

/// The keys of a file, each checked alone.
#[derive(Default)]
struct SingleKeys {
    /// The value of each valid key.
    values: BTreeMap<KeyPath, Value>,
    /// The keys the file wrote.
    written_keys: BTreeSet<KeyPath>,
    /// The findings.
    findings: Vec<Finding>,
    /// The places of the keys that replace those the file writes and that left the registry
    /// (REL-3.9).
    replacements: Vec<String>,
}

impl SingleKeys {
    /// Checks each key the file writes in `table`, the table `table_name` of `registry`.
    fn check_table(&mut self, table_name: &str, table: &toml::Table, registry: &Registry) {
        for (key_name, written) in table {
            if let Some(spec) = registry.key(table_name, key_name) {
                match check_value(written, &spec.kind, &spec.path.pointer()) {
                    Ok(value) => {
                        self.values.insert(spec.path.clone(), value);
                        self.written_keys.insert(spec.path.clone());
                    }
                    Err(findings) => self.findings.extend(findings),
                }
            } else if let Some(leaving) = registry.leaving(table_name, key_name) {
                self.replacements.extend_from_slice(&leaving.replaced_by);
                self.findings
                    .push(Finding::invalid(&leaving.path, leaving.replaced_by.clone()));
            } else {
                self.findings
                    .push(unknown(&pointer(&[table_name, key_name])));
            }
        }
    }

    /// Gives each key the file leaves out its constant default; a required key is a finding
    /// when its table is used, that is when the file holds that table with at least one key. The
    /// key that holds what replaces a key that left, as `identity.issuers` does, is not one
    /// while the file writes that key: its finding already names it (REL-3.9).
    fn add_defaults(&mut self, registry: &Registry, file: &toml::Table) {
        for spec in registry.keys() {
            let table = file.get(spec.path.table()).and_then(toml::Value::as_table);
            if table.is_some_and(|table| table.contains_key(spec.path.key())) {
                continue;
            }
            match &spec.default {
                KeyDefault::Constant(default) => {
                    self.values.insert(spec.path.clone(), default.clone());
                }
                KeyDefault::Required
                    if !self.is_replacement(&spec.path)
                        && table.is_some_and(|table| !table.is_empty()) =>
                {
                    self.findings.push(unknown(&spec.path.pointer()));
                }
                KeyDefault::Required | KeyDefault::Optional => {}
            }
        }
    }

    /// Whether `path` holds a key that replaces one the file writes and that left the registry.
    fn is_replacement(&self, path: &KeyPath) -> bool {
        let inside = format!("{}/", path.pointer());
        self.replacements
            .iter()
            .any(|place| place.starts_with(&inside))
    }
}

/// The finding `CYX_ADM_CONFIG_INVALID` at `place`, accepting nothing.
fn unknown(place: &str) -> Finding {
    Finding::new(
        ConfigurationCode::ConfigInvalid,
        place.to_owned(),
        Vec::new(),
    )
}

/// The refusal of a file that cannot be read as TOML: one finding at `""`.
fn whole_file_refusal() -> ConfigurationRefusal {
    ConfigurationRefusal::single(unknown(""))
}
