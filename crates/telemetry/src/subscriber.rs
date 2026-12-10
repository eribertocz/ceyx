//! The `tracing` subscriber that writes the technical log (ADM-6.9).

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use ceyx_clock_and_randomness::Clock;
use opentelemetry_sdk::logs::SdkLogger;
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Level, Metadata, Subscriber};

use crate::fields::EventFields;
use crate::line::build_line;
use crate::log_records::emit_record;
use crate::members::{checked_members, place_of};
use crate::sink::LineSink;
use crate::time::format_time;

/// Where the records of the technical log go.
enum Destination {
    /// Lines of JSON, to a sink.
    Lines(Arc<dyn LineSink>),
    /// OTLP log records, to the queue of logs through this logger.
    Records(SdkLogger),
}

/// The subscriber of the technical log: each event of level error, warning or information
/// becomes at most one record, holding only the members of ADM-6.9: a line, or an OTLP log
/// record when made by `OtlpExport::log_lines`. Spans write nothing.
pub struct LogLines {
    /// The clock that gives the time of each record.
    clock: Arc<dyn Clock>,
    /// Where the records go.
    destination: Destination,
    /// The identifier of the next span.
    next_span: AtomicU64,
}

impl LogLines {
    /// A subscriber that reads the time from `clock` and writes its lines to `sink`.
    #[must_use]
    pub fn new(clock: Arc<dyn Clock>, sink: Arc<dyn LineSink>) -> LogLines {
        LogLines {
            clock,
            destination: Destination::Lines(sink),
            next_span: AtomicU64::new(1),
        }
    }

    /// A subscriber that reads the time from `clock` and emits its records through `logger`.
    pub(crate) fn with_records(clock: Arc<dyn Clock>, logger: SdkLogger) -> LogLines {
        LogLines {
            clock,
            destination: Destination::Records(logger),
            next_span: AtomicU64::new(1),
        }
    }
}

/// The name of a level in a line, or `None` for a level that writes no line.
fn level_name(level: Level) -> Option<&'static str> {
    match level {
        Level::ERROR => Some("error"),
        Level::WARN => Some("warning"),
        Level::INFO => Some("information"),
        _ => None,
    }
}

impl Subscriber for LogLines {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        level_name(*metadata.level()).is_some()
    }

    fn new_span(&self, _attributes: &Attributes<'_>) -> Id {
        let identifier = self.next_span.fetch_add(1, Ordering::Relaxed);
        // The counter starts at 1; only a wrap after 2^64 spans gives 0, which `Id` refuses.
        Id::from_u64(identifier.max(1))
    }

    fn record(&self, _span: &Id, _values: &Record<'_>) {}

    fn record_follows_from(&self, _span: &Id, _follows: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let metadata = event.metadata();
        let Some(level) = level_name(*metadata.level()) else {
            return;
        };
        let mut fields = EventFields::default();
        event.record(&mut fields);
        let place = place_of(metadata.file(), metadata.line());
        let Some(members) = checked_members(fields, place) else {
            return;
        };
        let wall_time = self.clock.wall_time();
        match &self.destination {
            Destination::Lines(sink) => {
                let time = format_time(wall_time);
                sink.write_line(&build_line(time.as_deref(), level, &members));
            }
            Destination::Records(logger) => {
                emit_record(logger, *metadata.level(), wall_time, members);
            }
        }
    }

    fn enter(&self, _span: &Id) {}

    fn exit(&self, _span: &Id) {}
}
