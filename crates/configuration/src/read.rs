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
/// table or key, a value of the wrong type, form or bounds, a missing required key, and,
/// once every single key is valid, the findings of each cross rule, in their order. When there
/// is none, the rules of the registry that complete a configuration give their values
/// (CFG-1.8).
pub fn read(text: &str, registry: &Registry) -> Result<Configuration, ConfigurationRefusal> {
    let file: toml::Table = text.parse().map_err(|_| whole_file_refusal())?;
    let mut values = BTreeMap::new();
    let mut written_keys = BTreeSet::new();
    let mut findings = Vec::new();
    for (table_name, written) in &file {
        let Some(table) = written
            .as_table()
            .filter(|_| registry.has_table(table_name))
        else {
            findings.push(unknown(&pointer(&[table_name])));
            continue;
        };
        for (key_name, written) in table {
            match registry.key(table_name, key_name) {
                Some(spec) => match check_value(written, &spec.kind, &spec.path.pointer()) {
                    Ok(value) => {
                        values.insert(spec.path.clone(), value);
                        written_keys.insert(spec.path.clone());
                    }
                    Err(key_findings) => findings.extend(key_findings),
                },
                None => findings.push(unknown(&pointer(&[table_name, key_name]))),
            }
        }
    }
    add_defaults(registry, &file, &mut values, &mut findings);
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

/// Gives each key the file leaves out its constant default; a required key is a finding when
/// its table is used, that is when the file holds that table with at least one key.
fn add_defaults(
    registry: &Registry,
    file: &toml::Table,
    values: &mut BTreeMap<KeyPath, Value>,
    findings: &mut Vec<Finding>,
) {
    for spec in registry.keys() {
        let table = file.get(spec.path.table()).and_then(toml::Value::as_table);
        if table.is_some_and(|table| table.contains_key(spec.path.key())) {
            continue;
        }
        match &spec.default {
            KeyDefault::Constant(default) => {
                values.insert(spec.path.clone(), default.clone());
            }
            KeyDefault::Required if table.is_some_and(|table| !table.is_empty()) => {
                findings.push(unknown(&spec.path.pointer()));
            }
            KeyDefault::Required | KeyDefault::Optional => {}
        }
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
