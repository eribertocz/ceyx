//! Telemetry (8.5, number 4): the door of logs, traces and metrics.
//!
//! [`LogLines`] is the `tracing` subscriber of the technical log. Each event of level error,
//! warning or information becomes at most one record holding only the members of ADM-6.9, each
//! only when its value is in its form: every other field, the message and every field of a span
//! are dropped, so nothing secret reaches it (ADM-6.3, ERR-6.2). The time is the clock port's
//! (ENG-4.2). A line begins with `timestamp`, `level` and `message` (REL-4.6). The composition root installs the subscriber. On standard output a record is one
//! line of JSON, written to a [`LineSink`] ([`StandardOutput`] in a running server).
//!
//! [`OtlpExport`] sends logs and traces to OTLP destinations (ADM-6.8): the subscriber of
//! [`OtlpExport::log_lines`] turns each record into an OTLP log record, and the spans of
//! [`RequestTracer`] describe each request and its outbound calls (ADM-6.15). Each signal waits
//! in its own queue and leaves in batches on the rhythm of the clock port (ADM-6.10, ADM-6.12).
//! A request runs within its span ([`RequestSpan::run`]), so that the door that makes an outbound
//! call starts its span with [`start_call_of_request`] without knowing the request.
//! OTLP leaves only through the port [`OtlpSender`], which the door HTTP client implements:
//! telemetry never reaches the network by itself.
//!
//! [`OtlpExport::metrics`] gives the handle [`Metrics`], which records the metrics of 0.1.0
//! (ADM-6.11): `ceyx_requests_total`, `ceyx_request_duration_seconds`,
//! `ceyx_requests_in_progress`, `ceyx_storage_requests_total`,
//! `ceyx_storage_request_duration_seconds`, `ceyx_storage_conflicts_total`,
//! `ceyx_storage_void_steps_total`, `ceyx_feeds_round_age_seconds`, `ceyx_index_entries` and
//! `ceyx_servers_alive`, those of 0.2.0, `ceyx_sign_ins_total` and `ceyx_sessions_open`, and
//! those of 0.3.0, `ceyx_refusals_without_session_total`, `ceyx_requests_over_limit_total`,
//! `ceyx_activity_records_total`, `ceyx_activity_days_closed_total`,
//! `ceyx_maintenance_turns_total`, `ceyx_maintenance_turn_duration_seconds`,
//! `ceyx_index_memory_bytes` and `ceyx_imports_total`, and those of 0.5.0,
//! `ceyx_requests_refused_total`, `ceyx_event_streams_open`, `ceyx_person_queue_length`,
//! `ceyx_accipiter_queries_total`, `ceyx_accipiter_query_duration_seconds`,
//! `ceyx_accipiter_retries_total`, `ceyx_accipiter_queries_defective_total` and
//! `ceyx_receipts_refused_total`; the export itself counts
//! `ceyx_telemetry_dropped_total`. Their only labels are `door`, `route`, `outcome`,
//! `operation`, `work`, `class`, `decision` and `signal`, each value closed, and no label holds a name
//! (ADM-6.4). The gauges that are read, not counted, are recorded just before each call by what
//! [`OtlpExport::read_gauges`] is given. Each histogram in seconds has the buckets of ADM-6.14. Every 60 s on the clock
//! port, and once more at stop after logs and traces, all of them leave in one call, as
//! cumulative values (ADM-6.12). Each later metric of ADM-6.11 enters with the version in its
//! column "From", and not before.

mod adapter;
mod current_request;
mod export;
mod export_task;
mod exporters;
mod fields;
mod form;
mod line;
mod lock;
mod log_records;
mod members;
mod metrics;
mod metrics_pipeline;
mod queue;
mod request_tracer;
mod sender;
mod sink;
mod subscriber;
mod time;
mod trace_names;
mod trace_pipeline;

pub use current_request::{start_call_of_request, within_request};
pub use export::{OtlpDestinations, OtlpExport, Signal};
pub use line::{RecordLevel, panic_line, text_line};
pub use metrics::{
    ActivityOutcome, MaintenanceWork, Metrics, RefusedClass, RequestInProgress, RetryDecision,
    StorageOperation,
};
pub use request_tracer::{CallSpan, RequestSpan, RequestTracer};
pub use sender::{OtlpSendFailure, OtlpSendFuture, OtlpSender};
pub use sink::{LineSink, StandardOutput};
pub use subscriber::LogLines;
pub use trace_names::{CallName, Door, Outcome};

#[cfg(test)]
mod tests;
