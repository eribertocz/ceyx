//! The OTLP exporters of logs and traces and what describes the sender (ADM-6.8, ADM-6.13).
//! Every setting comes from here, never from an environment variable.

use std::sync::Arc;

use ceyx_contracts::error::Failure;
use opentelemetry::InstrumentationScope;
use opentelemetry::KeyValue;
use opentelemetry_otlp::{Protocol, RetryPolicy, WithExportConfig, WithHttpConfig};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::logs::{LogBatch, LogExporter, SdkLogRecord};
use opentelemetry_sdk::trace::{SpanData, SpanExporter};

use crate::adapter::SenderClient;
use crate::export_task::BatchExporter;
use crate::sender::OtlpSender;

/// The path of logs at a destination (ADM-6.8).
pub(crate) const LOGS_PATH: &str = "/v1/logs";
/// The path of traces at a destination (ADM-6.8).
pub(crate) const TRACES_PATH: &str = "/v1/traces";

/// A log record waiting to be sent, with its scope.
pub(crate) type QueuedLog = (SdkLogRecord, InstrumentationScope);

/// The resource of every call: `service.name` = `ceyx` and `service.version` = `version`, and
/// nothing else (ADM-6.13).
pub(crate) fn sender_resource(version: &'static str) -> Resource {
    Resource::builder_empty()
        .with_attributes([
            KeyValue::new("service.name", "ceyx"),
            KeyValue::new("service.version", version),
        ])
        .build()
}

/// The address of `path` at `destination`: the destination without one last `/`, then the path.
pub(crate) fn signal_address(destination: &str, path: &str) -> String {
    let base = destination.strip_suffix('/').unwrap_or(destination);
    format!("{base}{path}")
}

/// The exporter of logs to `address`, through `sender`.
pub(crate) struct LogsExporter(opentelemetry_otlp::LogExporter);

impl LogsExporter {
    /// The exporter of logs to `address`, through `sender`, describing the sender with
    /// `resource`.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when the exporter cannot be built.
    pub(crate) fn new(
        address: String,
        sender: Arc<dyn OtlpSender>,
        resource: &Resource,
    ) -> Result<Self, Failure> {
        let mut exporter = opentelemetry_otlp::LogExporter::builder()
            .with_http()
            .with_protocol(Protocol::HttpBinary)
            .with_endpoint(address)
            .with_http_client(SenderClient(sender))
            .with_retry_policy(RetryPolicy::disabled())
            .build()
            .map_err(|_| Failure::internal())?;
        exporter.set_resource(resource);
        Ok(Self(exporter))
    }
}

impl BatchExporter<QueuedLog> for LogsExporter {
    async fn export(&self, items: Vec<QueuedLog>) -> bool {
        let records: Vec<(&SdkLogRecord, &InstrumentationScope)> = items
            .iter()
            .map(|(record, scope)| (record, scope))
            .collect();
        self.0.export(LogBatch::new(&records)).await.is_ok()
    }
}

/// The exporter of spans to an address, through the port.
pub(crate) struct TracesExporter(opentelemetry_otlp::SpanExporter);

impl TracesExporter {
    /// The exporter of spans to `address`, through `sender`, describing the sender with
    /// `resource`.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when the exporter cannot be built.
    pub(crate) fn new(
        address: String,
        sender: Arc<dyn OtlpSender>,
        resource: &Resource,
    ) -> Result<Self, Failure> {
        let mut exporter = opentelemetry_otlp::SpanExporter::builder()
            .with_http()
            .with_protocol(Protocol::HttpBinary)
            .with_endpoint(address)
            .with_http_client(SenderClient(sender))
            .with_retry_policy(RetryPolicy::disabled())
            .build()
            .map_err(|_| Failure::internal())?;
        exporter.set_resource(resource);
        Ok(Self(exporter))
    }
}

impl BatchExporter<SpanData> for TracesExporter {
    async fn export(&self, items: Vec<SpanData>) -> bool {
        self.0.export(items).await.is_ok()
    }
}
