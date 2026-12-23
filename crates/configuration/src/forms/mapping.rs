//! The form of `roles.mapping` (REL-3.5): a table that gives one of a closed list of words to
//! each group it names.

use std::collections::BTreeMap;

use crate::finding::{ConfigurationCode, Finding};
use crate::key::pointer;
use crate::kind::{Value, ValueKind};

/// The longest group, in characters (CFG-1.7).
pub(crate) const LONGEST_GROUP: u32 = 256;

/// The mapping `value` written at `place`, of at most `most` groups to one of `words`, or every
/// finding: one at `place` when it is not a table or has too many groups, and one at each group
/// that is not of 1 to 256 characters, accepting its bounds, or whose word is not one of
/// `words`, accepting them.
pub(crate) fn check_mapping(
    value: &toml::Value,
    (words, most): (&'static [&'static str], u32),
    place: &str,
    kind: &ValueKind,
) -> Result<Value, Vec<Finding>> {
    let Some(table) = value.as_table() else {
        return Err(vec![invalid(place.to_owned(), kind.accepted())]);
    };
    let mut findings = Vec::new();
    if u32::try_from(table.len()).map_or(true, |length| length > most) {
        findings.push(invalid(place.to_owned(), kind.accepted()));
    }
    let mut mapping = BTreeMap::new();
    for (group, written) in table {
        let at_group = |accepted| invalid(format!("{place}{}", pointer(&[group])), accepted);
        let length = u32::try_from(group.chars().count()).unwrap_or(u32::MAX);
        if !(1..=LONGEST_GROUP).contains(&length) {
            findings.push(at_group(vec!["1".to_owned(), LONGEST_GROUP.to_string()]));
            continue;
        }
        let word = written
            .as_str()
            .and_then(|text| words.iter().find(|word| **word == text));
        if let Some(word) = word {
            mapping.insert(group.clone(), *word);
        } else {
            let accepted = words.iter().map(|word| (*word).to_owned()).collect();
            findings.push(at_group(accepted));
        }
    }
    if findings.is_empty() {
        Ok(Value::Mapping(mapping))
    } else {
        Err(findings)
    }
}

/// The finding `CYX_ADM_CONFIG_INVALID` at `place`, accepting `accepted`.
const fn invalid(place: String, accepted: Vec<String>) -> Finding {
    Finding::new(ConfigurationCode::ConfigInvalid, place, accepted)
}
