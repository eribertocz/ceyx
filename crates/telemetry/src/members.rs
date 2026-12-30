//! The members of a log record other than `timestamp` and `level`, each kept only when it is in its
//! form (ADM-6.9). The line of standard output and the OTLP log record are both made of them.

use crate::fields::EventFields;
use crate::form::{is_code, is_name, is_place, is_request_id, is_status};

/// The members of a record that has a valid `event`, in the order of ADM-6.9; a member outside
/// its form is absent.
pub(crate) struct RecordMembers {
    /// The record's fixed name, which a line and a log record give as `message` (REL-4.6).
    pub(crate) event: String,
    /// The identifier of the request, a lowercase UUID.
    pub(crate) request_id: Option<String>,
    /// A code of the registry.
    pub(crate) code: Option<String>,
    /// The source file and line, or the object the record is about.
    pub(crate) place: Option<String>,
    /// The code a neighbor answered.
    pub(crate) neighbor_code: Option<String>,
    /// The status a neighbor answered, from 100 to 599.
    pub(crate) neighbor_status: Option<i128>,
    /// The identifier a neighbor gave its answer, a lowercase UUID.
    pub(crate) neighbor_request_id: Option<String>,
}

/// The `place` of a source `file` and `line`: every `\` made `/`, then `:` and the line; `None`
/// when either is absent or the text is outside its form.
pub(crate) fn place_of(file: Option<&str>, line: Option<u32>) -> Option<String> {
    let place = format!("{}:{}", file?.replace('\\', "/"), line?);
    is_place(&place).then_some(place)
}

/// The members of `fields` that are in their form, or `None` when there is no valid `event`. The
/// place is the one `fields` name, else `place`, the source line.
pub(crate) fn checked_members(fields: EventFields, place: Option<String>) -> Option<RecordMembers> {
    let event = fields.event.filter(|event| is_name(event))?;
    Some(RecordMembers {
        event,
        request_id: fields.request_id.filter(|text| is_request_id(text)),
        code: fields.code.filter(|text| is_code(text)),
        place: fields.place.filter(|text| is_place(text)).or(place),
        neighbor_code: fields.neighbor_code.filter(|text| is_name(text)),
        neighbor_status: fields.neighbor_status.filter(|status| is_status(*status)),
        neighbor_request_id: fields
            .neighbor_request_id
            .filter(|text| is_request_id(text)),
    })
}
