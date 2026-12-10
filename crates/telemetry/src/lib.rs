//! Telemetry (8.5, number 4): the door of logs, traces and metrics.
//!
//! [`LogLines`] is the `tracing` subscriber of the technical log. Each event of level error,
//! warning or information becomes at most one record holding only the members of ADM-6.9, each
//! only when its value is in its form: every other field, the message and every field of a span
//! are dropped, so nothing secret reaches it (ADM-6.3, ERR-6.2). The time is the clock port's
//! (ENG-4.2). The composition root installs the subscriber. On standard output a record is one
//! line of JSON, written to a [`LineSink`] ([`StandardOutput`] in a running server).
//!
//! [`OtlpExport`] sends logs and traces to OTLP destinations (ADM-6.8): the subscriber of
//! [`OtlpExport::log_lines`] turns each record into an OTLP log record, and the spans of
//! [`RequestTracer`] describe each request and its outbound calls (ADM-6.15). Each signal waits
//! in its own queue and leaves in batches on the rhythm of the clock port (ADM-6.10, ADM-6.12).
//! OTLP leaves only through the port [`OtlpSender`], which the door HTTP client implements:
//! telemetry never reaches the network by itself. Metrics come next.

mod adapter;
mod export;
mod export_task;
mod exporters;
mod fields;
mod form;
mod line;
mod lock;
mod log_records;
mod members;
mod queue;
mod request_tracer;
mod sender;
mod sink;
mod subscriber;
mod time;
mod trace_names;
mod trace_pipeline;

pub use export::{OtlpDestinations, OtlpExport, Signal};
pub use request_tracer::{CallSpan, RequestSpan, RequestTracer};
pub use sender::{OtlpSendFailure, OtlpSendFuture, OtlpSender};
pub use sink::{LineSink, StandardOutput};
pub use subscriber::LogLines;
pub use trace_names::{CallName, Door, Outcome};

#[cfg(test)]
mod tests;
