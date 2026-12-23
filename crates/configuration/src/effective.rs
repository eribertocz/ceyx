//! The effective configuration, without secrets (CFG-1.6).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use std::path::Path;

use crate::configuration::Configuration;
use crate::forms::{Credentials, Destination, STANDARD_OUTPUT, shareable_group_toml};
use crate::kind::Value;

/// The effective configuration as a TOML document: every table and key in byte order of
/// their names, every key that has a value with its value as read or its default. A secret
/// is written as its reference, never its value; durations and sizes as their text. The same
/// configuration always gives the same bytes (ENG-4.1).
///
/// ```
/// use ceyx_configuration::{Registry, effective_text, read};
///
/// let file = "[storage]\nendpoint = 'https://s3.example.com'\nbucket = 'ceyx'\n";
/// let configuration = read(file, &Registry::installation()).unwrap();
/// let text = effective_text(&configuration);
/// assert!(text.starts_with("[observability]\nlogs = \"stdout\"\n\n[storage]\n"));
/// assert!(text.contains("\nregion = \"us-east-1\"\n"));
/// ```
#[must_use]
pub fn effective_text(configuration: &Configuration) -> String {
    let mut tables: BTreeMap<&str, Vec<(&str, &Value)>> = BTreeMap::new();
    for (path, value) in configuration.values() {
        tables
            .entry(path.table())
            .or_default()
            .push((path.key(), value));
    }
    let mut document = String::new();
    for (table, keys) in tables {
        if !document.is_empty() {
            document.push('\n');
        }
        let _ = writeln!(document, "[{table}]");
        for (key, value) in keys {
            let _ = writeln!(document, "{key} = {}", to_toml(value));
        }
    }
    document
}

/// The TOML value that writes `value`: a secret as its reference table.
pub(crate) fn to_toml(value: &Value) -> toml::Value {
    match value {
        Value::Boolean(boolean) => toml::Value::Boolean(*boolean),
        Value::Integer(integer) => toml::Value::Integer(*integer),
        Value::Text(text) => toml::Value::String(text.clone()),
        Value::Duration(duration) => toml::Value::String(duration.as_text().to_owned()),
        Value::Size(size) => toml::Value::String(size.as_text().to_owned()),
        Value::Choice(word) => toml::Value::String((*word).to_owned()),
        Value::List(items) => toml::Value::Array(items.iter().map(to_toml).collect()),
        Value::Secret(reference) => {
            let mut table = toml::Table::new();
            if let Some(path) = reference.file_path() {
                table.insert("file".to_owned(), path_text(path));
            }
            if let Some(name) = reference.variable_name() {
                table.insert("env".to_owned(), toml::Value::String(name.to_owned()));
            }
            toml::Value::Table(table)
        }
        Value::Path(path) => path_text(path),
        Value::Address(address) | Value::Destination(Destination::Otlp(address)) => {
            toml::Value::String(address.clone())
        }
        Value::Destination(Destination::StandardOutput) => {
            toml::Value::String(STANDARD_OUTPUT.to_owned())
        }
        Value::Credentials(credentials) => credentials_toml(credentials),
        Value::ShareableGroup(shareable) => shareable_group_toml(shareable),
        Value::Mapping(mapping) => mapping
            .iter()
            .map(|(group, word)| (group.clone(), toml::Value::String((*word).to_owned())))
            .collect::<toml::Table>()
            .into(),
        Value::IssuerEntry(entry) => entry
            .members()
            .iter()
            .map(|(name, value)| ((*name).to_owned(), to_toml(value)))
            .collect::<toml::Table>()
            .into(),
    }
}

/// The TOML value of `credentials`: its word, or the table `{ file = "<path>" }`.
fn credentials_toml(credentials: &Credentials) -> toml::Value {
    if let Credentials::File(path) = credentials {
        let mut table = toml::Table::new();
        table.insert("file".to_owned(), path_text(path));
        return toml::Value::Table(table);
    }
    toml::Value::String(credentials.word().unwrap_or_default().to_owned())
}

/// The TOML string of `path`. A path of the configuration was read from a TOML string, so it
/// is always UTF-8 and nothing is lost.
fn path_text(path: &Path) -> toml::Value {
    toml::Value::String(path.to_string_lossy().into_owned())
}
