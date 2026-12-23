//! The check of an issuer entry against the keys of REL-3.4.

use std::collections::BTreeMap;

use super::{ID, ISSUER, ISSUER_ENTRY_REQUIRED, IssuerEntry};
use crate::check::check_value;
use crate::finding::{ConfigurationCode, Finding};
use crate::installation::{IDENTITY, identity_keys};
use crate::key::{KeyPath, pointer};
use crate::kind::{KeyDefault, KeySpec, Value, ValueKind};

/// The longest name and the longest prefix of the groups, in characters.
const LONGEST_TEXT: u32 = 64;

/// The keys of an issuer entry, ordered by name, each as if it were a key of `identity`: those
/// of CFG-3.1 to CFG-3.6 and CFG-3.25, `id`, `name` and `group_prefix` (REL-3.4).
pub(crate) fn issuer_entry_keys() -> Vec<KeySpec> {
    let key = |name, kind, default| KeySpec {
        path: KeyPath::known(IDENTITY, name),
        kind,
        default,
    };
    let text = |least| ValueKind::Text {
        least,
        most: LONGEST_TEXT,
    };
    let mut keys = identity_keys();
    keys.extend([
        key(ID, ValueKind::Identifier, KeyDefault::Required),
        key("name", text(1), KeyDefault::Optional),
        key(
            "group_prefix",
            text(0),
            KeyDefault::Constant(Value::Text(String::new())),
        ),
    ]);
    keys.sort_by(|first, second| first.path.cmp(&second.path));
    keys
}

/// The issuer entry `value` written at `place`, or every finding: one at `place`, accepting the
/// required keys, when it is not a table; otherwise one at each key it does not have, at each
/// required key left out and at each value not in its form.
pub(crate) fn check_issuer_entry(value: &toml::Value, place: &str) -> Result<Value, Vec<Finding>> {
    let whole = || {
        let required = ISSUER_ENTRY_REQUIRED.map(str::to_owned).to_vec();
        vec![invalid(place.to_owned(), required)]
    };
    let table = value.as_table().ok_or_else(whole)?;
    let keys = issuer_entry_keys();
    let mut findings: Vec<Finding> = table
        .keys()
        .filter(|name| !keys.iter().any(|spec| spec.path.key() == name.as_str()))
        .map(|name| invalid(format!("{place}{}", pointer(&[name])), Vec::new()))
        .collect();
    let mut values = BTreeMap::new();
    for spec in keys {
        let name = spec.path.key().to_owned();
        let place = format!("{place}/{name}");
        let checked = match (table.get(&name), spec.default) {
            (Some(written), _) => check_value(written, &spec.kind, &place),
            (None, KeyDefault::Constant(default)) => Ok(default),
            (None, KeyDefault::Required) => Err(vec![invalid(place, Vec::new())]),
            (None, KeyDefault::Optional) => continue,
        };
        match checked {
            Ok(value) => {
                values.insert(name, value);
            }
            Err(key_findings) => findings.extend(key_findings),
        }
    }
    if findings.is_empty() {
        IssuerEntry::of(values)
            .map(|entry| Value::IssuerEntry(Box::new(entry)))
            .ok_or_else(whole)
    } else {
        Err(findings)
    }
}

/// The findings of the item `index` of the list at `place` when it is an issuer entry whose
/// `id` or `issuer` an earlier item of `earlier` has: one at each key it repeats, accepting
/// nothing (REL-3.4).
pub(crate) fn repeated_entry(
    earlier: &[Value],
    item: &Value,
    place: &str,
    index: usize,
) -> Vec<Finding> {
    let Value::IssuerEntry(entry) = item else {
        return Vec::new();
    };
    let repeats = |same: fn(&IssuerEntry, &IssuerEntry) -> bool| {
        earlier
            .iter()
            .any(|earlier| matches!(earlier, Value::IssuerEntry(other) if same(other, entry)))
    };
    [
        (ID, repeats(|first, second| first.id == second.id)),
        (
            ISSUER,
            repeats(|first, second| first.issuer == second.issuer),
        ),
    ]
    .into_iter()
    .filter(|(_, is_repeated)| *is_repeated)
    .map(|(name, _)| invalid(format!("{place}/{index}/{name}"), Vec::new()))
    .collect()
}

/// The finding `CYX_ADM_CONFIG_INVALID` at `place`, accepting `accepted`.
const fn invalid(place: String, accepted: Vec<String>) -> Finding {
    Finding::new(ConfigurationCode::ConfigInvalid, place, accepted)
}
