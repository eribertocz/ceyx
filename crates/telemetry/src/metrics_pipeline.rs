//! The pipeline of the metrics: one private reader, the OTLP exporter and the task that sends
//! every 60 s and once at stop (ADM-6.12).

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, Period, every};
use ceyx_contracts::error::Failure;
use opentelemetry::metrics::MeterProvider;
use opentelemetry_otlp::{Protocol, RetryPolicy, WithExportConfig, WithHttpConfig};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::error::OTelSdkResult;
use opentelemetry_sdk::metrics::data::ResourceMetrics;
use opentelemetry_sdk::metrics::exporter::PushMetricExporter;
use opentelemetry_sdk::metrics::reader::MetricReader;
use opentelemetry_sdk::metrics::{
    InstrumentKind, ManualReader, Pipeline, SdkMeterProvider, Temporality,
};
use opentelemetry_sdk::trace::SpanData;
use tokio::sync::Notify;
use tokio::task::JoinHandle;

use crate::adapter::SenderClient;
use crate::export::{LogsPart, Signal};
use crate::exporters::signal_address;
use crate::log_records::SCOPE;
use crate::metrics::{DropCount, Metrics, observe_dropped};
use crate::queue::Queue;
use crate::sender::OtlpSender;

/// The path of metrics at a destination (ADM-6.8).
pub(crate) const METRICS_PATH: &str = "/v1/metrics";
/// The period of the metrics (ADM-6.12).
pub(crate) const METRICS_PERIOD: Duration = Duration::from_mins(1);

/// The one reader of the provider: it delegates to a [`ManualReader`] the export task keeps.
#[derive(Clone)]
pub(crate) struct SharedReader(pub(crate) Arc<ManualReader>);

impl fmt::Debug for SharedReader {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SharedReader")
    }
}

impl MetricReader for SharedReader {
    fn register_pipeline(&self, pipeline: Weak<Pipeline>) {
        self.0.register_pipeline(pipeline);
    }

    fn collect(&self, metrics: &mut ResourceMetrics) -> OTelSdkResult {
        self.0.collect(metrics)
    }

    fn force_flush(&self) -> OTelSdkResult {
        self.0.force_flush()
    }

    fn shutdown_with_timeout(&self, timeout: Duration) -> OTelSdkResult {
        self.0.shutdown_with_timeout(timeout)
    }

    fn temporality(&self, kind: InstrumentKind) -> Temporality {
        self.0.temporality(kind)
    }
}

/// The provider of the metrics: the resource of the sender and the one reader `reader`.
pub(crate) fn metrics_provider(resource: Resource, reader: SharedReader) -> SdkMeterProvider {
    SdkMeterProvider::builder()
        .with_resource(resource)
        .with_reader(reader)
        .build()
}

/// The exporter of metrics to an address, through the port, with cumulative values.
pub(crate) struct MetricsExporter(opentelemetry_otlp::MetricExporter);

impl MetricsExporter {
    /// The exporter of metrics to `address`, through `sender`.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when the exporter cannot be built.
    pub(crate) fn new(address: String, sender: Arc<dyn OtlpSender>) -> Result<Self, Failure> {
        let exporter = opentelemetry_otlp::MetricExporter::builder()
            .with_http()
            .with_protocol(Protocol::HttpBinary)
            .with_endpoint(address)
            .with_http_client(SenderClient(sender))
            .with_retry_policy(RetryPolicy::disabled())
            .with_temporality(Temporality::Cumulative)
            .build()
            .map_err(|_| Failure::internal())?;
        Ok(Self(exporter))
    }
}

/// Records the gauges that are read, not counted, just before each call.
pub(crate) type GaugeReading = Box<dyn Fn(&Metrics) + Send + Sync>;

/// What the task of the metrics needs.
pub(crate) struct MetricsTask {
    /// The provider of the instruments, alive until the last call.
    pub(crate) provider: SdkMeterProvider,
    /// The clock of the period.
    pub(crate) clock: Arc<dyn Clock>,
    /// The period of the calls.
    pub(crate) period: Period,
    /// The reader the metrics are collected from.
    pub(crate) reader: Arc<ManualReader>,
    /// The exporter of the calls.
    pub(crate) exporter: MetricsExporter,
    /// The handle the gauges are recorded with.
    pub(crate) handle: Metrics,
    /// What reads the gauges, once it is known.
    pub(crate) gauges: Arc<OnceLock<GaugeReading>>,
    /// The calls dropped since the start.
    pub(crate) dropped: Arc<AtomicU64>,
    /// Told when the export stops.
    pub(crate) stopping: Arc<Notify>,
}

impl MetricsTask {
    /// Sends every metric each period, and one last time when the export stops.
    pub(crate) async fn run(self) {
        let mut interval = every(&*self.clock, self.period);
        loop {
            let stop = tokio::select! {
                biased;
                () = self.stopping.notified() => true,
                () = interval.tick() => false,
            };
            self.send().await;
            if stop {
                // Nothing is collected after the last call; a failed shutdown leaves nothing
                // to send.
                let _ = self.provider.shutdown();
                return;
            }
        }
    }

    /// Reads the gauges, collects every metric and sends them in one call; counts one drop when
    /// the call fails.
    async fn send(&self) {
        if let Some(read) = self.gauges.get() {
            read(&self.handle);
        }
        let mut metrics = ResourceMetrics::default();
        let sent = match self.reader.collect(&mut metrics) {
            Ok(()) => self.exporter.0.export(&metrics).await.is_ok(),
            Err(_) => false,
        };
        if !sent {
            self.dropped.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// What the export keeps of the metrics.
pub(crate) struct MetricsPart {
    /// The handle that records the metrics.
    pub(crate) handle: Metrics,
    /// What reads the gauges, once it is known.
    pub(crate) gauges: Arc<OnceLock<GaugeReading>>,
    /// The calls of metrics dropped since the start.
    pub(crate) dropped: Arc<AtomicU64>,
    /// Tells the task of metrics that the export stops.
    pub(crate) stopping: Arc<Notify>,
    /// The task of metrics, until [`OtlpExport::stop`] takes it.
    pub(crate) task: Mutex<Option<JoinHandle<()>>>,
}

/// The drop counts of the logs and the traces, for each that has a destination.
pub(crate) fn drop_counts(
    logs: Option<&LogsPart>,
    traces_queue: Option<&Arc<Queue<SpanData>>>,
) -> Vec<DropCount> {
    let mut counts: Vec<DropCount> = Vec::new();
    if let Some(logs) = logs {
        let queue = Arc::clone(&logs.queue);
        counts.push((Signal::Logs, Arc::new(move || queue.dropped())));
    }
    if let Some(queue) = traces_queue {
        let queue = Arc::clone(queue);
        counts.push((Signal::Traces, Arc::new(move || queue.dropped())));
    }
    counts
}

/// What the export of metrics starts from.
pub(crate) struct MetricsStart<'start> {
    /// The clock of the period.
    pub(crate) clock: &'start Arc<dyn Clock>,
    /// The port of the calls.
    pub(crate) sender: Arc<dyn OtlpSender>,
    /// The metrics destination.
    pub(crate) destination: &'start str,
    /// What describes the sender.
    pub(crate) resource: Resource,
    /// The drop counts of the other signals that have a destination.
    pub(crate) counts: Vec<DropCount>,
}

/// Starts the export of metrics: its provider with one reader, its instruments and its task.
///
/// # Errors
///
/// `CYX_INTERNAL` when the exporter cannot be built.
pub(crate) fn start_metrics(start: MetricsStart<'_>) -> Result<MetricsPart, Failure> {
    let period = Period::new(METRICS_PERIOD).ok_or_else(Failure::internal)?;
    let address = signal_address(start.destination, METRICS_PATH);
    let exporter = MetricsExporter::new(address, start.sender)?;
    let reader = Arc::new(ManualReader::default());
    let provider = metrics_provider(start.resource, SharedReader(Arc::clone(&reader)));
    let meter = provider.meter(SCOPE);
    let dropped = Arc::new(AtomicU64::new(0));
    let mut counts = start.counts;
    let metrics_dropped = Arc::clone(&dropped);
    counts.push((
        Signal::Metrics,
        Arc::new(move || metrics_dropped.load(Ordering::Relaxed)),
    ));
    observe_dropped(&meter, counts);
    let stopping = Arc::new(Notify::new());
    let handle = Metrics::recording(&meter);
    let gauges = Arc::new(OnceLock::new());
    let task = MetricsTask {
        provider,
        clock: Arc::clone(start.clock),
        period,
        reader,
        exporter,
        handle: handle.clone(),
        gauges: Arc::clone(&gauges),
        dropped: Arc::clone(&dropped),
        stopping: Arc::clone(&stopping),
    };
    Ok(MetricsPart {
        handle,
        gauges,
        dropped,
        stopping,
        task: Mutex::new(Some(tokio::spawn(task.run()))),
    })
}
