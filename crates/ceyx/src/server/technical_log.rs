//! The technical log of the server (ADM-6.8, REL-4.6): records on standard output, or sent to the
//! OTLP destination of `observability.logs`.

use std::sync::Arc;

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_configuration::{Configuration, Destination, KeyPath, Secrets};
use ceyx_contracts::error::Failure;
use ceyx_http_client::HttpClient;
use ceyx_telemetry::{LogLines, OtlpDestinations, OtlpExport, StandardOutput};

/// The technical log, for the life of the server; by default the one on standard output.
#[derive(Default)]
pub(crate) struct TechnicalLog(Option<OtlpExport>);

impl TechnicalLog {
    /// The log of `configuration`, the time of its records read from `clock`, and the subscriber
    /// that writes it. Its OTLP calls trust the authorities of `secrets` besides those of the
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
        let key = KeyPath::from_parts("observability", "logs").ok_or_else(Failure::internal)?;
        let Some(Destination::Otlp(address)) = configuration.destination(&key) else {
            let lines = LogLines::new(Arc::clone(clock), Arc::new(StandardOutput));
            return Ok((Self(None), lines));
        };
        let client = HttpClient::trusting(Arc::clone(clock), secrets.trusted_authorities())
            .map_err(|_| Failure::internal())?;
        let export = OtlpExport::start(
            Arc::clone(clock),
            Arc::clone(randomness),
            Arc::new(client),
            OtlpDestinations {
                logs: Some(address.clone()),
                traces: None,
                metrics: None,
            },
            env!("CARGO_PKG_VERSION"),
        )?;
        let lines = export.log_lines().ok_or_else(Failure::internal)?;
        Ok((Self(Some(export)), lines))
    }

    /// Sends what still waits, and ends.
    pub(crate) async fn stop(&self) {
        if let Some(export) = &self.0 {
            export.stop().await;
        }
    }
}
