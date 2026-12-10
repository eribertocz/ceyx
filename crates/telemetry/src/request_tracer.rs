//! The spans of a request and of the calls made for it (ADM-6.15). Their times come from the
//! clock port (ENG-4.2); nothing but the name and the attributes of ADM-6.15 enters them.

use std::sync::{Arc, Mutex};

use ceyx_clock_and_randomness::Clock;
use opentelemetry::trace::{SpanBuilder, SpanKind, SpanRef, Status, TraceContextExt, Tracer};
use opentelemetry::{Context, KeyValue};
use opentelemetry_sdk::trace::SdkTracer;
use uuid::Uuid;

use crate::lock::lock;
use crate::trace_names::{CallName, Door, Outcome};
use crate::trace_pipeline::{EndedSpans, PortIdentifiers};

/// What a tracer that sends shares with its spans.
pub(crate) struct TracerState {
    /// The clock of the times of the spans.
    pub(crate) clock: Arc<dyn Clock>,
    /// The tracer of the library, of scope `ceyx`.
    pub(crate) tracer: SdkTracer,
    /// The identifiers of the port.
    pub(crate) identifiers: PortIdentifiers,
    /// The spans ended by Ceyx's code.
    pub(crate) ended: EndedSpans,
    /// Held while a span is made, so that a prepared trace identifier goes to its own request.
    pub(crate) making: Mutex<()>,
}

/// Starts the span of each request. Without a traces destination it is disabled: its spans
/// send nothing.
#[derive(Clone)]
pub struct RequestTracer(Option<Arc<TracerState>>);

/// The span of one request. Dropped without [`RequestSpan::end`], it is not sent.
pub struct RequestSpan {
    /// The state of its tracer; `None` when nothing is sent.
    state: Option<Arc<TracerState>>,
    /// The context that holds the span of the library.
    context: Context,
}

/// The span of one outbound call made for a request. Dropped without [`CallSpan::end`], it is
/// not sent.
pub struct CallSpan {
    /// The state of its tracer; `None` when nothing is sent.
    state: Option<Arc<TracerState>>,
    /// The context that holds the span of the library.
    context: Context,
}

impl RequestTracer {
    /// The tracer that sends through `state`.
    pub(crate) fn sending(state: TracerState) -> Self {
        Self(Some(Arc::new(state)))
    }

    /// A tracer whose spans send nothing.
    #[must_use]
    pub fn disabled() -> Self {
        Self(None)
    }

    /// Starts the span of a request named `name` (the route, or the method alone), of the kind
    /// `Server`, with `ceyx.request_id` and `ceyx.door`. The name is static, so no text of the
    /// request can enter it (ADM-6.3).
    #[must_use]
    pub fn start_request(&self, name: &'static str, request_id: Uuid, door: Door) -> RequestSpan {
        let disabled = RequestSpan {
            state: None,
            context: Context::new(),
        };
        let Some(state) = &self.0 else {
            return disabled;
        };
        let Some(start) = state.clock.wall_time().system_time() else {
            return disabled;
        };
        let builder = SpanBuilder::from_name(name)
            .with_kind(SpanKind::Server)
            .with_start_time(start)
            .with_attributes([
                KeyValue::new("ceyx.request_id", request_id.to_string()),
                KeyValue::new("ceyx.door", door.name()),
            ]);
        let span = {
            let _making = lock(&state.making);
            if !state.identifiers.prepare_trace() {
                return disabled;
            }
            state.tracer.build_with_context(builder, &Context::new())
        };
        RequestSpan {
            state: Some(Arc::clone(state)),
            context: Context::new().with_span(span),
        }
    }
}

impl RequestSpan {
    /// Starts the span of `call`, a child of this span, of the kind `Client`.
    #[must_use]
    pub fn start_call(&self, call: CallName) -> CallSpan {
        let disabled = CallSpan {
            state: None,
            context: Context::new(),
        };
        let Some(state) = &self.state else {
            return disabled;
        };
        let Some(start) = state.clock.wall_time().system_time() else {
            return disabled;
        };
        if !self.context.span().span_context().is_valid() {
            return disabled;
        }
        let builder = SpanBuilder::from_name(call.name())
            .with_kind(SpanKind::Client)
            .with_start_time(start);
        let span = {
            let _making = lock(&state.making);
            state.tracer.build_with_context(builder, &self.context)
        };
        CallSpan {
            state: Some(Arc::clone(state)),
            context: Context::new().with_span(span),
        }
    }

    /// Ends the span with `outcome`, at the clock's time.
    pub fn end(self, outcome: Outcome) {
        if let Some(state) = &self.state {
            end_span(state, &self.context.span(), outcome);
        }
    }
}

impl CallSpan {
    /// Ends the span with `outcome`, at the clock's time.
    pub fn end(self, outcome: Outcome) {
        if let Some(state) = &self.state {
            end_span(state, &self.context.span(), outcome);
        }
    }
}

/// Sets `ceyx.outcome` and, when the outcome is not `ok`, the status error with an empty
/// description, then ends `span` at the clock's time. A span whose time does not fit is left
/// unended: it is not sent.
fn end_span(state: &TracerState, span: &SpanRef<'_>, outcome: Outcome) {
    let Some(end) = state.clock.wall_time().system_time() else {
        return;
    };
    span.set_attribute(KeyValue::new("ceyx.outcome", outcome.name()));
    if let Outcome::Error(_) = outcome {
        span.set_status(Status::error(""));
    }
    if span.is_recording() {
        lock(&state.ended).insert(span.span_context().span_id());
    }
    span.end_with_timestamp(end);
}
