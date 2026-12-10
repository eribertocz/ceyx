//! The identifiers of traces and spans from the port, and the processor that puts each ended
//! span in the queue of traces (ADM-6.15, ENG-4.2).

use std::collections::HashSet;
use std::fmt;
use std::sync::{Arc, Mutex};

use ceyx_clock_and_randomness::{Randomness, random_bytes};
use opentelemetry::Context;
use opentelemetry::trace::{SpanId, TraceId};
use opentelemetry_sdk::error::OTelSdkResult;
use opentelemetry_sdk::trace::{IdGenerator, Span, SpanData, SpanProcessor};

use crate::lock::lock;
use crate::queue::Queue;

/// An identifier of `N` random bytes; one of all zeros has its last byte set to 1.
fn identifier_bytes<const N: usize>(randomness: &dyn Randomness) -> Option<[u8; N]> {
    let mut bytes = random_bytes::<N>(randomness).ok()?;
    if bytes.iter().all(|byte| *byte == 0)
        && let Some(last) = bytes.last_mut()
    {
        *last = 1;
    }
    Some(bytes)
}

/// The identifiers of the port. The trace identifier of a request is drawn before its span
/// identifier, by [`PortIdentifiers::prepare_trace`]; a span made without a prepared trace
/// identifier gets the invalid one and is never sent.
#[derive(Clone)]
pub(crate) struct PortIdentifiers {
    /// The source of random bytes.
    randomness: Arc<dyn Randomness>,
    /// The trace identifier of the request span being made.
    prepared_trace: Arc<Mutex<Option<TraceId>>>,
}

impl PortIdentifiers {
    /// The identifiers drawn from `randomness`.
    pub(crate) fn new(randomness: Arc<dyn Randomness>) -> Self {
        Self {
            randomness,
            prepared_trace: Arc::new(Mutex::new(None)),
        }
    }

    /// Draws the trace identifier of the next request span; `false` when the randomness failed.
    pub(crate) fn prepare_trace(&self) -> bool {
        let trace = identifier_bytes::<16>(&*self.randomness).map(TraceId::from_bytes);
        let prepared = trace.is_some();
        *lock(&self.prepared_trace) = trace;
        prepared
    }
}

impl fmt::Debug for PortIdentifiers {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("PortIdentifiers")
    }
}

impl IdGenerator for PortIdentifiers {
    fn new_trace_id(&self) -> TraceId {
        lock(&self.prepared_trace)
            .take()
            .unwrap_or(TraceId::INVALID)
    }

    fn new_span_id(&self) -> SpanId {
        identifier_bytes::<8>(&*self.randomness).map_or(SpanId::INVALID, SpanId::from_bytes)
    }
}

/// The spans that `end` was called on and that the processor has not received yet. A span the
/// library ends on its own, when it is dropped, is not among them.
pub(crate) type EndedSpans = Arc<Mutex<HashSet<SpanId>>>;

/// The processor of the provider of traces: it puts each span ended by Ceyx's code, with valid
/// identifiers, in the queue.
pub(crate) struct QueueingSpanProcessor {
    /// The queue of traces.
    pub(crate) queue: Arc<Queue<SpanData>>,
    /// The spans ended by Ceyx's code.
    pub(crate) ended: EndedSpans,
}

impl fmt::Debug for QueueingSpanProcessor {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("QueueingSpanProcessor")
    }
}

impl SpanProcessor for QueueingSpanProcessor {
    fn on_start(&self, _span: &mut Span, _context: &Context) {}

    fn on_end(&self, span: SpanData) {
        let ended = lock(&self.ended).remove(&span.span_context.span_id());
        if ended && span.span_context.is_valid() {
            self.queue.push(span);
        }
    }

    fn force_flush(&self) -> OTelSdkResult {
        Ok(())
    }

    fn shutdown_with_timeout(&self, _timeout: std::time::Duration) -> OTelSdkResult {
        Ok(())
    }
}
