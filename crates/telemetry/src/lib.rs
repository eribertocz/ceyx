//! Telemetry (8.5, number 4): the door of logs, traces and metrics.
//!
//! [`LogLines`] is the `tracing` subscriber of the technical log. Each event of level error,
//! warning or information becomes at most one line of JSON, written to a [`LineSink`]
//! ([`StandardOutput`] in a running server). A line holds only the members of ADM-6.9, each only
//! when its value is in its form: every other field, the message and every field of a span are
//! dropped, so nothing secret reaches it (ADM-6.3, ERR-6.2). The time is the clock port's
//! (ENG-4.2). The composition root installs the subscriber. The export to an OpenTelemetry
//! destination comes later.

mod fields;
mod form;
mod line;
mod members;
mod sink;
mod subscriber;
mod time;

pub use sink::{LineSink, StandardOutput};
pub use subscriber::LogLines;

#[cfg(test)]
mod tests;
