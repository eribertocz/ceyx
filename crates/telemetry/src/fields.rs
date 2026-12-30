//! Reads the fields of an event that a log line may hold; drops every other one (ADM-6.9).

use std::fmt;

use tracing::field::{Field, Visit};

/// The fields of an event named in ADM-6.9, as given, before their form is checked. When a name
/// appears twice, the first value counts.
#[derive(Debug, Default)]
pub(crate) struct EventFields {
    /// The text of `event`.
    pub(crate) event: Option<String>,
    /// The text of `request_id`.
    pub(crate) request_id: Option<String>,
    /// The text of `code`.
    pub(crate) code: Option<String>,
    /// The text of `place`, for a record about an object rather than about its source line.
    pub(crate) place: Option<String>,
    /// The text of `neighbor_code`.
    pub(crate) neighbor_code: Option<String>,
    /// The integer of `neighbor_status`.
    pub(crate) neighbor_status: Option<i128>,
    /// The text of `neighbor_request_id`.
    pub(crate) neighbor_request_id: Option<String>,
}

impl EventFields {
    /// The slot of the text field named `name`, or `None` for a name a line never holds.
    fn text_slot(&mut self, name: &str) -> Option<&mut Option<String>> {
        match name {
            "event" => Some(&mut self.event),
            "request_id" => Some(&mut self.request_id),
            "code" => Some(&mut self.code),
            "place" => Some(&mut self.place),
            "neighbor_code" => Some(&mut self.neighbor_code),
            "neighbor_request_id" => Some(&mut self.neighbor_request_id),
            _ => None,
        }
    }

    /// Keeps `integer` as `neighbor_status` when `field` is that field and it has no value yet.
    fn keep_status(&mut self, field: &Field, integer: i128) {
        if field.name() == "neighbor_status" && self.neighbor_status.is_none() {
            self.neighbor_status = Some(integer);
        }
    }
}

impl Visit for EventFields {
    fn record_str(&mut self, field: &Field, value: &str) {
        if let Some(slot @ None) = self.text_slot(field.name()) {
            *slot = Some(value.to_owned());
        }
    }

    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        if let Some(slot @ None) = self.text_slot(field.name()) {
            *slot = Some(format!("{value:?}"));
        }
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        self.keep_status(field, i128::from(value));
    }

    fn record_i64(&mut self, field: &Field, value: i64) {
        self.keep_status(field, i128::from(value));
    }

    fn record_i128(&mut self, _field: &Field, _value: i128) {}

    fn record_u128(&mut self, _field: &Field, _value: u128) {}

    fn record_f64(&mut self, _field: &Field, _value: f64) {}

    fn record_bool(&mut self, _field: &Field, _value: bool) {}

    fn record_bytes(&mut self, _field: &Field, _value: &[u8]) {}

    fn record_error(&mut self, _field: &Field, _value: &(dyn std::error::Error + 'static)) {}
}
