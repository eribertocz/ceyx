//! The export of logs, traces and metrics to OTLP destinations (ADM-6.8 to ADM-6.15).

use std::future::Future;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, Period, Randomness};
use ceyx_contracts::error::Failure;
use opentelemetry::logs::LoggerProvider;
use opentelemetry::trace::TracerProvider;
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::logs::SdkLoggerProvider;
use opentelemetry_sdk::trace::{Sampler, SdkTracerProvider, SpanData, SpanLimits};
use tokio::task::JoinHandle;

use crate::export_task::run;
use crate::exporters::{
    LOGS_PATH, LogsExporter, QueuedLog, TRACES_PATH, TracesExporter, sender_resource,
    signal_address,
};
use crate::lock::lock;
use crate::log_records::{QueueingLogProcessor, SCOPE};
use crate::metrics::Metrics;
use crate::metrics_pipeline::{MetricsPart, MetricsStart, drop_counts, start_metrics};
use crate::queue::Queue;
use crate::request_tracer::{RequestTracer, TracerState};
use crate::sender::OtlpSender;
use crate::subscriber::LogLines;
use crate::trace_pipeline::{PortIdentifiers, QueueingSpanProcessor};

/// The period of the batches of logs and traces (ADM-6.12).
const BATCH_PERIOD: Duration = Duration::from_secs(5);

/// The OTLP destinations of the signals, as configured (ADM-6.8); `None` sends nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OtlpDestinations {
    /// The destination of logs.
    pub logs: Option<String>,
    /// The destination of traces.
    pub traces: Option<String>,
    /// The destination of metrics.
    pub metrics: Option<String>,
}

/// A signal sent over OTLP.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
    /// Logs.
    Logs,
    /// Traces.
    Traces,
    /// Metrics.
    Metrics,
}

impl Signal {
    /// The name of the signal: `logs`, `traces` or `metrics` (ADM-6.11).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Signal::Logs => "logs",
            Signal::Traces => "traces",
            Signal::Metrics => "metrics",
        }
    }
}

/// What the export keeps of the logs.
pub(crate) struct LogsPart {
    /// The queue of logs.
    pub(crate) queue: Arc<Queue<QueuedLog>>,
    /// The provider whose processor fills the queue.
    provider: SdkLoggerProvider,
}

/// The export to the OTLP destinations: one queue and one task per destination given.
pub struct OtlpExport {
    /// The clock of the times of the records.
    clock: Arc<dyn Clock>,
    /// The logs, when a logs destination was given.
    logs: Option<LogsPart>,
    /// The queue of traces, when a traces destination was given.
    traces_queue: Option<Arc<Queue<SpanData>>>,
    /// The tracer of requests; disabled without a traces destination.
    tracer: RequestTracer,
    /// The tasks of logs and traces, until [`OtlpExport::stop`] takes them.
    tasks: Mutex<Vec<JoinHandle<()>>>,
    /// The metrics, when a metrics destination was given.
    metrics: Option<MetricsPart>,
}

impl OtlpExport {
    /// Starts the export: one task per destination given, none when there is none. It must be
    /// called inside a `tokio` runtime. `version` is the version of the server (ADM-6.13).
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when an exporter cannot be built.
    pub fn start(
        clock: Arc<dyn Clock>,
        randomness: Arc<dyn Randomness>,
        sender: Arc<dyn OtlpSender>,
        destinations: OtlpDestinations,
        version: &'static str,
    ) -> Result<OtlpExport, Failure> {
        let period = Period::new(BATCH_PERIOD).ok_or_else(Failure::internal)?;
        let resource = sender_resource(version);
        let mut tasks = Vec::new();
        let logs = match destinations.logs {
            Some(destination) => {
                let (part, task) = start_logs(&clock, period, &sender, &destination, &resource)?;
                tasks.push(task);
                Some(part)
            }
            None => None,
        };
        let (traces_queue, tracer) = match destinations.traces {
            Some(destination) => {
                let traces = start_traces(
                    &clock,
                    period,
                    randomness,
                    Arc::clone(&sender),
                    &destination,
                    resource.clone(),
                )?;
                tasks.push(traces.task);
                (Some(traces.queue), traces.tracer)
            }
            None => (None, RequestTracer::disabled()),
        };
        let metrics = match destinations.metrics {
            Some(destination) => {
                let counts = drop_counts(logs.as_ref(), traces_queue.as_ref());
                let start = MetricsStart {
                    clock: &clock,
                    sender,
                    destination: &destination,
                    resource,
                    counts,
                };
                Some(start_metrics(start)?)
            }
            None => None,
        };
        Ok(OtlpExport {
            clock,
            logs,
            traces_queue,
            tracer,
            tasks: Mutex::new(tasks),
            metrics,
        })
    }

    /// The subscriber whose records go to the logs destination, or `None` without one. It
    /// takes the same events and the same members as [`LogLines::new`].
    #[must_use]
    pub fn log_lines(&self) -> Option<LogLines> {
        let logs = self.logs.as_ref()?;
        let logger = logs.provider.logger(SCOPE);
        Some(LogLines::with_records(Arc::clone(&self.clock), logger))
    }

    /// The tracer of requests; disabled without a traces destination.
    #[must_use]
    pub fn request_tracer(&self) -> RequestTracer {
        self.tracer.clone()
    }

    /// The handle that records the metrics; it records nothing without a metrics destination.
    #[must_use]
    pub fn metrics(&self) -> Metrics {
        self.metrics
            .as_ref()
            .map_or_else(Metrics::disabled, |metrics| metrics.handle.clone())
    }

    /// Has `read` record the gauges that are read, not counted, just before each call of the
    /// metrics; the first `read` given stays. Without a metrics destination it is never called.
    pub fn read_gauges(&self, read: impl Fn(&Metrics) + Send + Sync + 'static) {
        if let Some(metrics) = &self.metrics {
            let _ = metrics.gauges.set(Box::new(read));
        }
    }

    /// The items of `signal` dropped since the start (ADM-6.10).
    #[must_use]
    pub fn dropped(&self, signal: Signal) -> u64 {
        match signal {
            Signal::Logs => self.logs.as_ref().map_or(0, |logs| logs.queue.dropped()),
            Signal::Traces => self
                .traces_queue
                .as_ref()
                .map_or(0, |queue| queue.dropped()),
            Signal::Metrics => self
                .metrics
                .as_ref()
                .map_or(0, |metrics| metrics.dropped.load(Ordering::Relaxed)),
        }
    }

    /// Stops the export: from now on every new item is dropped and counted; each task lets its
    /// call in progress finish, sends everything that still waits in one last call, and ends.
    /// Once the tasks of logs and traces have ended, the task of metrics sends every metric in
    /// one last call, with the drops they reached, and ends. The future ends when every task
    /// has ended.
    pub fn stop(&self) -> impl Future<Output = ()> + use<> {
        if let Some(logs) = &self.logs {
            logs.queue.close();
        }
        if let Some(queue) = &self.traces_queue {
            queue.close();
        }
        let tasks = std::mem::take(&mut *lock(&self.tasks));
        let metrics = self
            .metrics
            .as_ref()
            .and_then(|metrics| Some((Arc::clone(&metrics.stopping), lock(&metrics.task).take()?)));
        async move {
            for task in tasks {
                // A task that ended by a panic has nothing left to send.
                let _ = task.await;
            }
            if let Some((stopping, task)) = metrics {
                stopping.notify_one();
                // A task that ended by a panic has nothing left to send.
                let _ = task.await;
            }
        }
    }
}

/// Starts the export of logs to `destination`: its queue, its provider and its task.
///
/// # Errors
///
/// `CYX_INTERNAL` when the exporter cannot be built.
fn start_logs(
    clock: &Arc<dyn Clock>,
    period: Period,
    sender: &Arc<dyn OtlpSender>,
    destination: &str,
    resource: &Resource,
) -> Result<(LogsPart, JoinHandle<()>), Failure> {
    let address = signal_address(destination, LOGS_PATH);
    let exporter = LogsExporter::new(address, Arc::clone(sender), resource)?;
    let queue = Arc::new(Queue::new());
    let processor = QueueingLogProcessor(Arc::clone(&queue));
    let provider = SdkLoggerProvider::builder()
        .with_resource(resource.clone())
        .with_log_processor(processor)
        .build();
    let task = run(Arc::clone(clock), period, Arc::clone(&queue), exporter);
    Ok((LogsPart { queue, provider }, tokio::spawn(task)))
}

/// What the export of traces starts with.
struct TracesStart {
    /// The queue of traces.
    queue: Arc<Queue<SpanData>>,
    /// The tracer whose spans go to the queue.
    tracer: RequestTracer,
    /// The task of traces.
    task: JoinHandle<()>,
}

/// Starts the export of traces to `destination`: its queue, its tracer and its task.
///
/// # Errors
///
/// `CYX_INTERNAL` when the exporter cannot be built.
fn start_traces(
    clock: &Arc<dyn Clock>,
    period: Period,
    randomness: Arc<dyn Randomness>,
    sender: Arc<dyn OtlpSender>,
    destination: &str,
    resource: Resource,
) -> Result<TracesStart, Failure> {
    let address = signal_address(destination, TRACES_PATH);
    let exporter = TracesExporter::new(address, sender, &resource)?;
    let queue = Arc::new(Queue::new());
    let tracer = traces_tracer(clock, randomness, &queue, resource);
    let task = run(Arc::clone(clock), period, Arc::clone(&queue), exporter);
    Ok(TracesStart {
        queue,
        tracer,
        task: tokio::spawn(task),
    })
}

/// The tracer of requests whose spans go to `queue`: always sampled, with the identifiers of
/// `randomness` and the times of `clock`.
fn traces_tracer(
    clock: &Arc<dyn Clock>,
    randomness: Arc<dyn Randomness>,
    queue: &Arc<Queue<SpanData>>,
    resource: Resource,
) -> RequestTracer {
    let identifiers = PortIdentifiers::new(randomness);
    let ended = Arc::default();
    let processor = QueueingSpanProcessor {
        queue: Arc::clone(queue),
        ended: Arc::clone(&ended),
    };
    let provider = SdkTracerProvider::builder()
        .with_sampler(Sampler::AlwaysOn)
        .with_span_limits(SpanLimits::default())
        .with_resource(resource)
        .with_id_generator(identifiers.clone())
        .with_span_processor(processor)
        .build();
    RequestTracer::sending(TracerState {
        clock: Arc::clone(clock),
        tracer: provider.tracer(SCOPE),
        identifiers,
        ended,
        making: Mutex::new(()),
    })
}
