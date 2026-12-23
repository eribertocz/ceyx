//! What the server lets an operator see of itself (ADM-6.8): the technical log, on standard output
//! (REL-4.6) or sent to the OTLP destination of `observability.logs`, and the metrics and the
//! traces sent to those of `observability.metrics` and `observability.traces`, absent by default.

use std::sync::Arc;

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_configuration::{Configuration, Destination, KeyPath, Secrets};
use ceyx_contracts::error::Failure;
use ceyx_http_client::HttpClient;
use ceyx_telemetry::{
    LogLines, Metrics, OtlpDestinations, OtlpExport, RequestTracer, StandardOutput,
};

/// The export of a server, for its whole life; by default none: nothing is sent and nothing is
/// kept for sending.
#[derive(Default)]
pub(crate) struct Observability(Option<OtlpExport>);

/// The OTLP address of `observability.<signal>`, when `configuration` names one.
///
/// # Errors
///
/// `CYX_INTERNAL` when it is not a key.
fn address(configuration: &Configuration, signal: &str) -> Result<Option<String>, Failure> {
    let key = KeyPath::from_parts("observability", signal).ok_or_else(Failure::internal)?;
    Ok(match configuration.destination(&key) {
        Some(Destination::Otlp(address)) => Some(address.clone()),
        _ => None,
    })
}

impl Observability {
    /// The export of `configuration`, its times read from `clock`, and the subscriber that writes
    /// the technical log. Its OTLP calls trust the authorities of `secrets` besides those of the
    /// platform (REL-3.3). It must be called inside a `tokio` runtime.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when the export cannot be built.
    pub(crate) fn open(
        configuration: &Configuration,
        secrets: &Secrets,
        clock: &Arc<dyn Clock>,
        randomness: &Arc<dyn Randomness>,
    ) -> Result<(Self, LogLines), Failure> {
        let destinations = OtlpDestinations {
            logs: address(configuration, "logs")?,
            traces: address(configuration, "traces")?,
            metrics: address(configuration, "metrics")?,
        };
        let on_standard_output = || LogLines::new(Arc::clone(clock), Arc::new(StandardOutput));
        if destinations == OtlpDestinations::default() {
            return Ok((Self(None), on_standard_output()));
        }
        let client = HttpClient::trusting(Arc::clone(clock), secrets.trusted_authorities())
            .map_err(|_| Failure::internal())?;
        let export = OtlpExport::start(
            Arc::clone(clock),
            Arc::clone(randomness),
            Arc::new(client),
            destinations,
            env!("CARGO_PKG_VERSION"),
        )?;
        let lines = export.log_lines().unwrap_or_else(on_standard_output);
        Ok((Self(Some(export)), lines))
    }

    /// The handle the server counts with; it records nothing without a destination.
    pub(crate) fn metrics(&self) -> Metrics {
        self.0
            .as_ref()
            .map_or_else(Metrics::disabled, OtlpExport::metrics)
    }

    /// The tracer of the requests; it sends nothing without a destination.
    pub(crate) fn tracer(&self) -> RequestTracer {
        self.0
            .as_ref()
            .map_or_else(RequestTracer::disabled, OtlpExport::request_tracer)
    }

    /// Has `read` record the gauges just before each call of the metrics.
    pub(crate) fn read_gauges(&self, read: impl Fn(&Metrics) + Send + Sync + 'static) {
        if let Some(export) = &self.0 {
            export.read_gauges(read);
        }
    }

    /// Sends what still waits, and ends.
    pub(crate) async fn stop(&self) {
        if let Some(export) = &self.0 {
            export.stop().await;
        }
    }
}
