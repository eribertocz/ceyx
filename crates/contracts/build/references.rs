//! The targets of `$ref` and the names the generated source gives them: the statics of the
//! common forms, of the contracts and of the `$defs` entries, and the entries a schema reaches.

use std::collections::BTreeSet;

use serde_json::Value;

use super::check::{FORM_REFERENCE, LOCAL_REFERENCE, SCHEMA_SUFFIX};

/// The start of the name of every contract Ceyx owns.
pub const CONTRACT_PREFIX: &str = "ceyx.";

/// The prefix of the statics of the common forms.
pub const FORM_PREFIX: &str = "FORM";

/// What a `$ref` names.
pub enum Target<'text> {
    /// A common form, by name.
    Form(&'text str),
    /// An entry of the `$defs` of the same schema, by name.
    Local(&'text str),
    /// The schema itself: `#`.
    Itself,
    /// Another contract, such as `ceyx.error`.
    Contract(&'text str),
}

impl<'text> Target<'text> {
    /// What `target`, the text of a `$ref` the check accepted, names.
    pub fn of(target: &'text str) -> Self {
        if let Some(form) = target.strip_prefix(FORM_REFERENCE) {
            Self::Form(form)
        } else if let Some(name) = target.strip_prefix(LOCAL_REFERENCE) {
            Self::Local(name)
        } else if target == "#" {
            Self::Itself
        } else {
            Self::Contract(target.strip_suffix(SCHEMA_SUFFIX).unwrap_or(target))
        }
    }
}

/// `name` in upper case, with every character that is not a letter or a digit as `_`.
pub fn upper_name(name: &str) -> String {
    name.chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect()
}

/// The name of the static of the entry `name` of the `$defs` of the schema whose statics start
/// with `prefix`; for the common forms, the static of the form.
pub fn entry_static(prefix: &str, name: &str) -> String {
    format!("{prefix}_{}", upper_name(name))
}

/// The name of the static of the contract `contract`, such as `STEP_SCHEMA` for `ceyx.step`.
pub fn contract_static(contract: &str) -> String {
    let short = contract.strip_prefix(CONTRACT_PREFIX).unwrap_or(contract);
    format!("{}_SCHEMA", upper_name(short))
}

/// The entries of the `$defs` of `schema` that `schema` reaches, outside its `$defs` or
/// through entries it reaches, by `prefix` and name: `#/$defs/<name>` for local entries, or
/// the start of a `$ref` to a common form.
pub fn reached_entries(schema: &Value, prefix: &str) -> BTreeSet<String> {
    let entries = schema["$defs"].as_object().cloned().unwrap_or_default();
    let mut reached = BTreeSet::new();
    let mut outside = schema.clone();
    if let Some(object) = outside.as_object_mut() {
        object.remove("$defs");
    }
    let mut waiting = vec![outside];
    while let Some(next) = waiting.pop() {
        let mut found = BTreeSet::new();
        collect_targets(&next, prefix, &mut found);
        for name in found {
            if let Some(entry) = entries.get(&name)
                && reached.insert(name)
            {
                waiting.push(entry.clone());
            }
        }
    }
    reached
}

/// Adds to `found` the name of every `$ref` of `schema` that starts with `prefix`.
pub fn collect_targets(schema: &Value, prefix: &str, found: &mut BTreeSet<String>) {
    match schema {
        Value::Object(object) => {
            if let Some(name) = object
                .get("$ref")
                .and_then(Value::as_str)
                .and_then(|target| target.strip_prefix(prefix))
            {
                found.insert(name.to_owned());
            }
            for inner in object.values() {
                collect_targets(inner, prefix, found);
            }
        }
        Value::Array(list) => {
            for inner in list {
                collect_targets(inner, prefix, found);
            }
        }
        _ => {}
    }
}
