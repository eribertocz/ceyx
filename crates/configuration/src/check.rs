//! Checking one value of the file against the kind of its key (CFG-1.2, CFG-1.3, CFG-1.4,
//! CFG-1.7), and the brand color against the tests of DSG-2.5 (ADM-2.5).

use crate::brand::{BrandColor, check_brand_color};
use crate::duration::Duration;
use crate::finding::{ConfigurationCode, Finding};
use crate::forms::{
    Credentials, check_form, check_issuer_entry, check_mapping, check_shareable_group, path,
    repeated_entry, repeated_group,
};
use crate::key::pointer;
use crate::kind::{Value, ValueKind};
use crate::secret::SecretReference;
use crate::size::Size;

/// The value `value` written at `place` checked against `kind`, or its findings: one at
/// `place` when it is of the wrong type, not in the form of its kind or out of its bounds,
/// and one for each wrong item of a list. A finding never holds the written value.
pub(crate) fn check_value(
    value: &toml::Value,
    kind: &ValueKind,
    place: &str,
) -> Result<Value, Vec<Finding>> {
    match kind {
        ValueKind::List { item, least, most } => {
            check_list(value, item, (*least, *most), place, kind)
        }
        ValueKind::Subset(words) => check_subset(value, words, place, kind),
        ValueKind::Credentials => check_credentials(value, place),
        ValueKind::Color => check_color(value, place),
        ValueKind::ShareableGroup => check_shareable_group(value, place),
        ValueKind::Secrets { most } => check_secrets(value, *most, place),
        ValueKind::Mapping { words, most } => check_mapping(value, (words, *most), place, kind),
        ValueKind::IssuerEntry => check_issuer_entry(value, place),
        _ => check_single(value, kind).ok_or_else(|| vec![invalid(place, kind)]),
    }
}

/// The value `value` of a kind that is neither a list nor credentials, or `None` when it is of
/// the wrong type, not in the form of its kind or out of its bounds.
fn check_single(value: &toml::Value, kind: &ValueKind) -> Option<Value> {
    match kind {
        ValueKind::Boolean => value.as_bool().map(Value::Boolean),
        ValueKind::Integer { least, most } => value
            .as_integer()
            .filter(|integer| (least..=most).contains(&integer))
            .map(Value::Integer),
        ValueKind::Text { least, most } => value
            .as_str()
            .filter(|text| {
                u32::try_from(text.chars().count())
                    .is_ok_and(|length| (least..=most).contains(&&length))
            })
            .map(|text| Value::Text(text.to_owned())),
        ValueKind::Duration { least, most } => value
            .as_str()
            .and_then(Duration::parse)
            .filter(|duration| (least..=most).contains(&duration))
            .map(Value::Duration),
        ValueKind::Size { least, most } => value
            .as_str()
            .and_then(Size::parse)
            .filter(|size| (least..=most).contains(&size))
            .map(Value::Size),
        ValueKind::Choice(words) => value
            .as_str()
            .and_then(|text| words.iter().find(|word| **word == text))
            .map(|word| Value::Choice(word)),
        ValueKind::PathOrSecret if value.is_str() => value
            .as_str()
            .filter(|text| path(text).is_some())
            .and_then(SecretReference::file)
            .map(Value::Secret),
        ValueKind::Secret | ValueKind::PathOrSecret => value
            .as_table()
            .and_then(secret_reference)
            .map(Value::Secret),
        _ => value.as_str().and_then(|text| check_form(text, kind)),
    }
}

/// The brand color `value` written at `place`, or its finding: `CYX_ADM_CONFIG_INVALID` when
/// it is not a color, `CYX_DSG_BRAND_REFUSED` when it fails a test of DSG-2.5 (ADM-2.5).
fn check_color(value: &toml::Value, place: &str) -> Result<Value, Vec<Finding>> {
    let color = check_single(value, &ValueKind::Color)
        .ok_or_else(|| vec![invalid(place, &ValueKind::Color)])?;
    let brand = match &color {
        Value::Text(text) => BrandColor::parse(text),
        _ => None,
    };
    match brand.map(check_brand_color) {
        Some(Err(refusal)) => Err(vec![Finding::brand_refused(place.to_owned(), refusal)]),
        Some(Ok(())) | None => Ok(color),
    }
}

/// The credentials `value` written at `place` (CFG-1.7), or every finding: one at `place`
/// when it is neither a word of the credentials nor a table with `file`, one at
/// `place/file` when its file is not a path, and one at `place/<name>` for each other key.
fn check_credentials(value: &toml::Value, place: &str) -> Result<Value, Vec<Finding>> {
    let whole = || vec![invalid(place, &ValueKind::Credentials)];
    if let Some(word) = value.as_str() {
        return Credentials::from_word(word)
            .map(Value::Credentials)
            .ok_or_else(whole);
    }
    let Some(table) = value.as_table() else {
        return Err(whole());
    };
    let Some(file) = table.get("file") else {
        return Err(whole());
    };
    let mut findings: Vec<Finding> = table
        .keys()
        .filter(|name| name.as_str() != "file")
        .map(|name| {
            Finding::new(
                ConfigurationCode::ConfigInvalid,
                format!("{place}{}", pointer(&[name])),
                Vec::new(),
            )
        })
        .collect();
    let path = file.as_str().and_then(path);
    if path.is_none() {
        findings.push(invalid(&format!("{place}/file"), &ValueKind::Path));
    }
    match path {
        Some(path) if findings.is_empty() => Ok(Value::Credentials(Credentials::File(path))),
        _ => Err(findings),
    }
}

/// The secrets `value` written at `place` (REL-3.6): a list of 1 to `most` of them, or one alone,
/// which is a list of one; or every finding, one at `place` when it is neither.
fn check_secrets(value: &toml::Value, most: u32, place: &str) -> Result<Value, Vec<Finding>> {
    if value.is_array() {
        let list = ValueKind::List {
            item: Box::new(ValueKind::Secret),
            least: 1,
            most,
        };
        return check_value(value, &list, place);
    }
    check_value(value, &ValueKind::Secret, place).map(|secret| Value::List(vec![secret]))
}

/// The list `value` written at `place`, of items of the kind `item` and from `least` to
/// `most` of them, or every finding: one at `place` when it is not an array or has too few or
/// too many items, one at `place/<index>` for each wrong item, and one at the group of each
/// shareable group whose group an earlier one has (CFG-3.8), or at the `id` or the `issuer` of an
/// issuer entry that repeats one (REL-3.4). An empty list that must have
/// items is a finding with `accepted` empty, as CFG-1.7 says of a role list.
fn check_list(
    value: &toml::Value,
    item: &ValueKind,
    (least, most): (u32, u32),
    place: &str,
    kind: &ValueKind,
) -> Result<Value, Vec<Finding>> {
    let Some(items) = value.as_array() else {
        return Err(vec![invalid(place, kind)]);
    };
    let mut findings = Vec::new();
    if items.is_empty() && least > 0 {
        findings.push(Finding::new(
            ConfigurationCode::ConfigInvalid,
            place.to_owned(),
            Vec::new(),
        ));
    } else if u32::try_from(items.len()).map_or(true, |length| !(least..=most).contains(&length)) {
        findings.push(invalid(place, kind));
    }
    let mut checked = Vec::with_capacity(items.len());
    for (index, written) in items.iter().enumerate() {
        match check_value(written, item, &format!("{place}/{index}")) {
            Ok(value) => {
                findings.extend(repeated_group(&checked, &value, place, index));
                findings.extend(repeated_entry(&checked, &value, place, index));
                checked.push(value);
            }
            Err(item_findings) => findings.extend(item_findings),
        }
    }
    if findings.is_empty() {
        Ok(Value::List(checked))
    } else {
        Err(findings)
    }
}

/// The subset of `words` written at `place` (CFG-1.7), or every finding, each accepting the
/// words: one at `place` when it is not an array or is empty, one at `place/<index>` for each
/// item that is not one of the words, and one at each item that repeats an earlier one.
fn check_subset(
    value: &toml::Value,
    words: &'static [&'static str],
    place: &str,
    kind: &ValueKind,
) -> Result<Value, Vec<Finding>> {
    let Some(items) = value.as_array().filter(|items| !items.is_empty()) else {
        return Err(vec![invalid(place, kind)]);
    };
    let mut findings = Vec::new();
    let mut chosen: Vec<&'static str> = Vec::with_capacity(items.len());
    for (index, written) in items.iter().enumerate() {
        let word = written
            .as_str()
            .and_then(|text| words.iter().find(|word| **word == text));
        match word {
            Some(word) if !chosen.contains(word) => chosen.push(word),
            _ => findings.push(invalid(&format!("{place}/{index}"), kind)),
        }
    }
    if findings.is_empty() {
        Ok(Value::List(chosen.into_iter().map(Value::Choice).collect()))
    } else {
        Err(findings)
    }
}

/// The reference written as `table`: exactly one key, `file` with a non-empty path or `env`
/// with the name of a variable (CFG-1.4).
fn secret_reference(table: &toml::Table) -> Option<SecretReference> {
    let mut entries = table.iter();
    let (name, written) = entries.next()?;
    if entries.next().is_some() {
        return None;
    }
    let text = written.as_str()?;
    match name.as_str() {
        "file" => SecretReference::file(text),
        "env" => SecretReference::variable(text),
        _ => None,
    }
}

/// The finding `CYX_ADM_CONFIG_INVALID` at `place` for a value of the kind `kind`.
fn invalid(place: &str, kind: &ValueKind) -> Finding {
    Finding::new(
        ConfigurationCode::ConfigInvalid,
        place.to_owned(),
        kind.accepted(),
    )
}
