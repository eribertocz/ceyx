//! The OTLP log record of an event and the processor that puts it in the queue of logs
//! (ADM-6.9, ADM-6.10).

use std::fmt;
use std::sync::Arc;

use ceyx_clock_and_randomness::WallTime;
use opentelemetry::InstrumentationScope;
use opentelemetry::logs::{AnyValue, LogRecord, Logger, Severity};
use opentelemetry_sdk::error::OTelSdkResult;
use opentelemetry_sdk::logs::{LogProcessor, SdkLogRecord, SdkLogger};
use tracing::Level;

use crate::exporters::QueuedLog;
use crate::members::RecordMembers;
use crate::queue::Queue;
use crate::time::format_time;

/// The scope of every log record, span and metric (ADM-6.9).
pub(crate) const SCOPE: &str = "ceyx";

/// The severity of `level` and its text, or `None` for a level that writes no record.
fn severity_of(level: Level) -> Option<(Severity, &'static str)> {
    match level {
        Level::ERROR => Some((Severity::Error, "ERROR")),
        Level::WARN => Some((Severity::Warn, "WARN")),
        Level::INFO => Some((Severity::Info, "INFO")),
        _ => None,
    }
}

/// The instant 1970-01-01T00:00:00Z, which OTLP writes as a time of zero: an absent time.
const ABSENT_TIME: WallTime = WallTime::from_unix_nanoseconds(0);

/// Emits through `logger` the record of an event of `level` at `wall_time` with `members`: its
/// attributes are the members in the order of ADM-6.9, its times the wall time when inside the
/// years of `time`, and it has no body.
///
/// When `time` is left out, both times are absent: the library requires an observed time and
/// would otherwise write its own, so the record gets the epoch, which OTLP sends as zero, that
/// is, as no time.
pub(crate) fn emit_record(
    logger: &SdkLogger,
    level: Level,
    wall_time: WallTime,
    members: RecordMembers,
) {
    let Some((severity, severity_text)) = severity_of(level) else {
        return;
    };
    let mut record = logger.create_log_record();
    let inside_years = format_time(wall_time).is_some();
    if inside_years && let Some(time) = wall_time.system_time() {
        record.set_timestamp(time);
        record.set_observed_timestamp(time);
    } else if let Some(absent) = ABSENT_TIME.system_time() {
        record.set_observed_timestamp(absent);
    }
    record.set_severity_number(severity);
    record.set_severity_text(severity_text);
    record.add_attribute("event", members.event);
    let texts = [
        ("request_id", members.request_id),
        ("code", members.code),
        ("place", members.place),
        ("neighbor_code", members.neighbor_code),
    ];
    for (name, value) in texts {
        if let Some(value) = value {
            record.add_attribute(name, value);
        }
    }
    if let Some(status) = members
        .neighbor_status
        .and_then(|status| i64::try_from(status).ok())
    {
        record.add_attribute("neighbor_status", AnyValue::Int(status));
    }
    logger.emit(record);
}

/// The processor of the provider of logs: it puts a copy of each record in the queue.
pub(crate) struct QueueingLogProcessor(pub(crate) Arc<Queue<QueuedLog>>);

impl fmt::Debug for QueueingLogProcessor {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("QueueingLogProcessor")
    }
}

impl LogProcessor for QueueingLogProcessor {
    fn emit(&self, record: &mut SdkLogRecord, scope: &InstrumentationScope) {
        self.0.push((record.clone(), scope.clone()));
    }

    fn force_flush(&self) -> OTelSdkResult {
        Ok(())
    }
}
