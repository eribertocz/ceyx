//! Checking one value of the file against the kind of its key (CFG-1.2, CFG-1.3, CFG-1.4).

use crate::duration::Duration;
use crate::finding::{ConfigurationCode, Finding};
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
    let checked = match kind {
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
        ValueKind::List { item, most } => return check_list(value, item, *most, place, kind),
        ValueKind::Secret => value
            .as_table()
            .and_then(secret_reference)
            .map(Value::Secret),
    };
    checked.ok_or_else(|| vec![invalid(place, kind)])
}

/// The list `value` written at `place`, of items of the kind `item` and at most `most` of
/// them, or every finding: one at `place` when it is not an array or is too long, and one at
/// `place/<index>` for each wrong item.
fn check_list(
    value: &toml::Value,
    item: &ValueKind,
    most: u32,
    place: &str,
    kind: &ValueKind,
) -> Result<Value, Vec<Finding>> {
    let Some(items) = value.as_array() else {
        return Err(vec![invalid(place, kind)]);
    };
    let mut findings = Vec::new();
    if u32::try_from(items.len()).map_or(true, |length| length > most) {
        findings.push(invalid(place, kind));
    }
    let mut checked = Vec::with_capacity(items.len());
    for (index, written) in items.iter().enumerate() {
        match check_value(written, item, &format!("{place}/{index}")) {
            Ok(value) => checked.push(value),
            Err(item_findings) => findings.extend(item_findings),
        }
    }
    if findings.is_empty() {
        Ok(Value::List(checked))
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
