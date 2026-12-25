//! The spans of a request and of the calls made for it (ADM-6.15). Their times come from the
//! clock port (ENG-4.2); nothing but the name and the attributes of ADM-6.15 enters them.

use std::future::Future;
use std::sync::{Arc, Mutex};

use ceyx_clock_and_randomness::{Clock, MonotonicInstant, WallTime};
use opentelemetry::trace::{SpanBuilder, SpanKind, SpanRef, Status, TraceContextExt, Tracer};
use opentelemetry::{Context, KeyValue};
use opentelemetry_sdk::trace::SdkTracer;
use uuid::Uuid;

use crate::current_request::run_with;
use crate::lock::lock;
use crate::time::otlp_time;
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

/// A span that was started and is sent once it ends.
#[derive(Clone)]
struct StartedSpan {
    /// The state of its tracer.
    state: Arc<TracerState>,
    /// The context that holds the span of the library.
    context: Context,
    /// The wall time it started at.
    wall_time: WallTime,
    /// The same instant of the clock that never goes back.
    monotonic: MonotonicInstant,
}

/// The request a call is made for, as every task that works for it holds it.
#[derive(Clone)]
pub(crate) struct RequestParent(Option<StartedSpan>);

/// The span of one request. Dropped without [`RequestSpan::end`], it is not sent.
pub struct RequestSpan(RequestParent);

/// The span of one outbound call made for a request. Dropped without [`CallSpan::end`], it is
/// not sent.
pub struct CallSpan(Option<StartedSpan>);

impl StartedSpan {
    /// Starts through `state` the span `make` builds from its start time; `None` when that time
    /// cannot be written or `make` gives none.
    fn start(
        state: &Arc<TracerState>,
        make: impl FnOnce(WallTime) -> Option<Context>,
    ) -> Option<Self> {
        let (wall_time, monotonic) = (state.clock.wall_time(), state.clock.monotonic());
        let context = make(otlp_time(wall_time))?;
        Some(Self {
            state: Arc::clone(state),
            context,
            wall_time,
            monotonic,
        })
    }

    /// Sets `ceyx.outcome` and, when the outcome is not `ok`, the status error with an empty
    /// description, then ends the span: at its start and the time that passed since, so that a
    /// wall clock set back never ends a span before it starts.
    fn end(&self, outcome: Outcome) {
        let state = &self.state;
        let passed = state
            .clock
            .monotonic()
            .duration_since(self.monotonic)
            .unwrap_or_default();
        let passed = i128::try_from(passed.as_nanos()).unwrap_or(i128::MAX);
        let end = self.wall_time.unix_nanoseconds().saturating_add(passed);
        let Some(end) = otlp_time(WallTime::from_unix_nanoseconds(end)).system_time() else {
            return;
        };
        let span: SpanRef<'_> = self.context.span();
        span.set_attribute(KeyValue::new("ceyx.outcome", outcome.name()));
        if let Outcome::Error(_) = outcome {
            span.set_status(Status::error(""));
        }
        if span.is_recording() {
            lock(&state.ended).insert(span.span_context().span_id());
        }
        span.end_with_timestamp(end);
    }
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
        let span = self.0.as_ref().and_then(|state| {
            StartedSpan::start(state, |start| {
                let builder = SpanBuilder::from_name(name)
                    .with_kind(SpanKind::Server)
                    .with_start_time(start.system_time()?)
                    .with_attributes([
                        KeyValue::new("ceyx.request_id", request_id.to_string()),
                        KeyValue::new("ceyx.door", door.name()),
                    ]);
                let _making = lock(&state.making);
                if !state.identifiers.prepare_trace() {
                    return None;
                }
                let span = state.tracer.build_with_context(builder, &Context::new());
                Some(Context::new().with_span(span))
            })
        });
        RequestSpan(RequestParent(span))
    }
}

impl RequestParent {
    /// Starts the span of `call`, a child of the span of the request, of the kind `Client`.
    pub(crate) fn start_call(&self, call: CallName) -> CallSpan {
        let Some(request) = &self.0 else {
            return CallSpan::disabled();
        };
        if !request.context.span().span_context().is_valid() {
            return CallSpan::disabled();
        }
        let state = &request.state;
        CallSpan(StartedSpan::start(state, |start| {
            let builder = SpanBuilder::from_name(call.name())
                .with_kind(SpanKind::Client)
                .with_start_time(start.system_time()?);
            let _making = lock(&state.making);
            let span = state.tracer.build_with_context(builder, &request.context);
            Some(Context::new().with_span(span))
        }))
    }
}

impl RequestSpan {
    /// Starts the span of `call`, a child of this span, of the kind `Client`.
    #[must_use]
    pub fn start_call(&self, call: CallName) -> CallSpan {
        self.0.start_call(call)
    }

    /// Runs `future`, the work of the request: the calls started in it with
    /// [`start_call_of_request`](crate::start_call_of_request) are children of this span.
    pub fn run<Answer>(
        &self,
        future: impl Future<Output = Answer>,
    ) -> impl Future<Output = Answer> {
        run_with(self.0.clone(), future)
    }

    /// Ends the span with `outcome`, at the clock's time.
    pub fn end(self, outcome: Outcome) {
        if let Some(span) = &self.0.0 {
            span.end(outcome);
        }
    }
}

impl CallSpan {
    /// A span that sends nothing.
    pub(crate) const fn disabled() -> Self {
        Self(None)
    }

    /// Ends the span with `outcome`, at the clock's time.
    pub fn end(self, outcome: Outcome) {
        if let Some(span) = &self.0 {
            span.end(outcome);
        }
    }
}
