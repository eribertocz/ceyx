//! Builds one log line of standard output from its members (ADM-6.9).

use crate::members::RecordMembers;

/// The line of `members`, with `time` when inside its years and `level`. Every value is already
/// in a form with no character to escape.
pub(crate) fn build_line(time: Option<&str>, level: &str, members: &RecordMembers) -> String {
    let mut line = String::from("{");
    push_text(&mut line, "time", time);
    push_text(&mut line, "level", Some(level));
    push_text(&mut line, "event", Some(&members.event));
    push_text(&mut line, "request_id", members.request_id.as_deref());
    push_text(&mut line, "code", members.code.as_deref());
    push_text(&mut line, "place", members.place.as_deref());
    push_text(&mut line, "neighbor_code", members.neighbor_code.as_deref());
    if let Some(status) = members.neighbor_status {
        push_name(&mut line, "neighbor_status");
        line.push_str(&status.to_string());
    }
    line.push('}');
    line
}

/// Appends the member `name` with the string `value`, when there is one.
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
