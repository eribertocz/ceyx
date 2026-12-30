//! Builds one log line of standard output from its members (REL-4.6, ADM-6.9).

use std::fmt::Write as _;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::error::ErrorCode;

use crate::members::{RecordMembers, place_of};
use crate::time::format_time;

/// The level of a log line (REL-4.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordLevel {
    /// `error`.
    Error,
    /// `warn`.
    Warn,
    /// `info`.
    Info,
}

impl RecordLevel {
    /// The name of the level in a line.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warn => "warn",
            Self::Info => "info",
        }
    }
}

/// The log line of a line `ceyx serve` prints (REL-4.7), without its line end: `message` is
/// `text`, whatever its characters, and there is no other member than its `timestamp` and
/// `level`.
#[must_use]
pub fn text_line(wall_time: WallTime, level: RecordLevel, text: &str) -> String {
    let mut line = String::from("{");
    push_text(&mut line, "timestamp", Some(&format_time(wall_time)));
    push_text(&mut line, "level", Some(level.name()));
    push_text(&mut line, "message", Some(&escaped(text)));
    line.push('}');
    line
}

/// The log line, without its line end, of a panic at `line` of the source `file`: the record
/// `panicked`, of level `error`, with the code `CYX_INTERNAL`.
#[must_use]
pub fn panic_line(wall_time: WallTime, file: Option<&str>, line: Option<u32>) -> String {
    let members = RecordMembers {
        event: "panicked".to_owned(),
        request_id: None,
        code: Some(ErrorCode::INTERNAL.as_str().to_owned()),
        place: place_of(file, line),
        neighbor_code: None,
        neighbor_status: None,
        neighbor_request_id: None,
    };
    build_line(&format_time(wall_time), RecordLevel::Error, &members)
}

/// `text` as the characters of a JSON string, in ASCII.
fn escaped(text: &str) -> String {
    let mut written = String::with_capacity(text.len());
    let mut units = [0_u16; 2];
    for character in text.chars() {
        match character {
            '"' | '\\' => {
                written.push('\\');
                written.push(character);
            }
            ' '..='~' => written.push(character),
            _ => {
                for unit in character.encode_utf16(&mut units) {
                    // Writing to a `String` never fails.
                    let _ = write!(written, "\\u{unit:04x}");
                }
            }
        }
    }
    written
}

/// The line of `members`, with its `timestamp` and `level`. Every value is already in a form with
/// no character to escape.
pub(crate) fn build_line(timestamp: &str, level: RecordLevel, members: &RecordMembers) -> String {
    let mut line = String::from("{");
    push_text(&mut line, "timestamp", Some(timestamp));
    push_text(&mut line, "level", Some(level.name()));
    push_text(&mut line, "message", Some(&members.event));
    push_text(&mut line, "request_id", members.request_id.as_deref());
    push_text(&mut line, "code", members.code.as_deref());
    push_text(&mut line, "place", members.place.as_deref());
    push_text(&mut line, "neighbor_code", members.neighbor_code.as_deref());
    if let Some(status) = members.neighbor_status {
        push_name(&mut line, "neighbor_status");
        line.push_str(&status.to_string());
    }
    push_text(
        &mut line,
        "neighbor_request_id",
        members.neighbor_request_id.as_deref(),
    );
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
