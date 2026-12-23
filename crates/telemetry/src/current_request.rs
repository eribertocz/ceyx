//! The span of the request a task runs for (ADM-6.15): held by the task itself, so that a call made
//! deep below the handler finds its parent without every module in between naming it.

use std::future::Future;

use crate::request_tracer::{CallSpan, RequestParent};
use crate::trace_names::CallName;

tokio::task_local! {
    /// The parent of the calls of the task; none in a task that runs for no request.
    static PARENT: RequestParent;
}

/// Runs `future` with `parent` as the parent of its calls.
pub(crate) async fn run_with<Answer>(
    parent: RequestParent,
    future: impl Future<Output = Answer>,
) -> Answer {
    PARENT.scope(parent, future).await
}

/// Starts the span of `call`, a child of the request this task runs for; one that sends nothing
/// when it runs for none.
#[must_use]
pub fn start_call_of_request(call: CallName) -> CallSpan {
    PARENT
        .try_with(|parent| parent.start_call(call))
        .unwrap_or_else(|_| CallSpan::disabled())
}

/// `future`, for a task of its own that goes on with the work of the request this task runs for:
/// its calls stay children of that request.
pub fn within_request<Answer>(
    future: impl Future<Output = Answer>,
) -> impl Future<Output = Answer> {
    let parent = PARENT.try_with(Clone::clone).ok();
    async move {
        match parent {
            Some(parent) => run_with(parent, future).await,
            None => future.await,
        }
    }
}
