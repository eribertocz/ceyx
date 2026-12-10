//! Builds one log line from its members, each only when in its form (ADM-6.9).

use crate::fields::EventFields;
use crate::form::{is_code, is_name, is_place, is_request_id, is_status};

/// What a line is made of, before forms are checked.
pub(crate) struct LineParts {
    /// The formatted time, when inside its years.
    pub(crate) time: Option<String>,
    /// The name of the level.
    pub(crate) level: &'static str,
    /// The fields read from the event.
    pub(crate) fields: EventFields,
    /// The place in the code, when known and in its form.
    pub(crate) place: Option<String>,
}

/// The `place` of a source `file` and `line`: every `\` made `/`, then `:` and the line; `None`
/// when either is absent or the text is outside its form.
pub(crate) fn place_of(file: Option<&str>, line: Option<u32>) -> Option<String> {
    let place = format!("{}:{}", file?.replace('\\', "/"), line?);
    is_place(&place).then_some(place)
}

/// The line of `parts`, or `None` when it has no valid `event`.
pub(crate) fn build_line(parts: LineParts) -> Option<String> {
    let LineParts {
        time,
        level,
        fields,
        place,
    } = parts;
    let event = fields.event.filter(|event| is_name(event))?;
    let mut line = String::from("{");
    push_text(&mut line, "time", time.as_deref());
    push_text(&mut line, "level", Some(level));
    push_text(&mut line, "event", Some(&event));
    let request_id = fields.request_id.filter(|text| is_request_id(text));
    push_text(&mut line, "request_id", request_id.as_deref());
    push_text(
        &mut line,
        "code",
        fields.code.as_deref().filter(|text| is_code(text)),
    );
    push_text(&mut line, "place", place.as_deref());
    let neighbor_code = fields.neighbor_code.filter(|text| is_name(text));
    push_text(&mut line, "neighbor_code", neighbor_code.as_deref());
    if let Some(status) = fields.neighbor_status.filter(|status| is_status(*status)) {
        push_name(&mut line, "neighbor_status");
        line.push_str(&status.to_string());
    }
    line.push('}');
    Some(line)
}

/// Appends the member `name` with the string `value`, when there is one. The value is already
/// in a form with no character to escape.
fn push_text(line: &mut String, name: &str, value: Option<&str>) {
    if let Some(value) = value {
        push_name(line, name);
        line.push('"');
        line.push_str(value);
        line.push('"');
    }
}

/// Appends the separator, when a member comes before, and `"name":`.
fn push_name(line: &mut String, name: &str) {
    if line.len() > 1 {
        line.push(',');
    }
    line.push('"');
    line.push_str(name);
    line.push_str("\":");
}
