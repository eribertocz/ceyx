//! The requests in course and what is known of each query after it came (Accipiter API-6).

use std::sync::Arc;

use serde_json::{Value, json};
use tokio::sync::watch;

use crate::body::Ending;
use crate::laboratory::Laboratory;
use crate::operation::Operation;
use crate::problem::Problem;
use crate::seen::Turn;

/// Where a query is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    /// It is being answered.
    Running,
    /// The caller took all of its result.
    Succeeded,
    /// It ended with an error or was cut.
    Failed,
    /// The caller left it or cancelled it.
    Cancelled,
}

impl State {
    /// Its name in the status of a request.
    const fn name(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }
}

/// What is known of a query, from the moment it is admitted.
pub(crate) struct Record {
    /// Who asked.
    pub(crate) person: String,
    /// Where it is.
    pub(crate) state: State,
    /// The rows of its result.
    pub(crate) rows: usize,
    /// The bytes of its result.
    pub(crate) bytes: usize,
    /// Its receipt, once it was signed.
    pub(crate) receipt: Option<String>,
    /// The error it ended with.
    error: Option<Problem>,
    /// Its place in the limits of its person, while it is running.
    turn: Option<Turn>,
    /// Tells its answer to stop; dropped with the record, it tells the same.
    stop: watch::Sender<bool>,
}

impl Record {
    /// Ends the query in `state`, with `error`, and frees its place. One that ended stays as it
    /// was; the answer says whether it was running.
    fn end(&mut self, state: State, error: Option<Problem>) -> bool {
        let was_running = self.state == State::Running;
        if was_running {
            self.state = state;
            self.error = error;
            self.turn = None;
        }
        was_running
    }

    /// Cancels the query: its answer stops where it is, without its end. The answer says whether
    /// it was running.
    pub(crate) fn cancel(&mut self) -> bool {
        let was_running = self.end(State::Cancelled, Some(Problem::of("ACC_REC_CANCELLED")));
        if was_running {
            self.stop.send_replace(true);
        }
        was_running
    }

    /// The status of the query `request_id`, as Accipiter answers it.
    pub(crate) fn status(&self, request_id: &str) -> Value {
        let is_sent = self.state == State::Succeeded;
        let error = self.error.as_ref().map(|error| error.document(request_id));
        json!({
            "request_id": request_id,
            "status": self.state.name(),
            "queue_position": null,
            "rows_sent": if is_sent { self.rows } else { 0 },
            "bytes_sent": if is_sent { self.bytes } else { 0 },
            "error": error,
        })
    }
}

/// A request in course, from its head to the last byte of its answer. When it is dropped before
/// its end is told, the caller left it.
pub(crate) struct Course {
    /// The laboratory.
    laboratory: Arc<Laboratory>,
    /// The function.
    pub(crate) operation: Operation,
    /// The identifier.
    pub(crate) request_id: String,
    /// Its place in the limits of its person, while it lasts; that of a query is in its record.
    pub(crate) turn: Option<Turn>,
    /// Tells a query to stop.
    stopped: Option<watch::Receiver<bool>>,
    /// How many times everything seen was forgotten before it came.
    since: u64,
    /// Whether its end was told.
    is_over: bool,
}

impl Course {
    /// The request `request_id` of `operation`.
    pub(crate) fn new(
        laboratory: Arc<Laboratory>,
        operation: Operation,
        request_id: String,
    ) -> Self {
        Self {
            since: laboratory.watch.times_forgotten(),
            laboratory,
            operation,
            request_id,
            turn: None,
            stopped: None,
            is_over: false,
        }
    }

    /// Opens the record of a query of `person`, which can be found and cancelled from now on.
    pub(crate) fn record(&mut self, person: &str) {
        let stop = watch::Sender::new(false);
        self.stopped = Some(stop.subscribe());
        let record = Record {
            person: person.to_owned(),
            state: State::Running,
            rows: 0,
            bytes: 0,
            receipt: None,
            error: None,
            turn: self.turn.take(),
            stop,
        };
        let mut records = self.laboratory.records();
        records.insert(self.request_id.clone(), record);
    }

    /// Waits until the query is told to stop; for ever when it is not a query.
    pub(crate) fn stopped(&self) -> impl Future<Output = ()> + Send + use<> {
        let stopped = self.stopped.clone();
        async move {
            match stopped {
                // An error is a record that was forgotten: its query stops too.
                Some(mut stopped) => drop(stopped.wait_for(|stops| *stops).await),
                None => std::future::pending().await,
            }
        }
    }

    /// Ends a query with `problem`.
    pub(crate) fn fail(&self, problem: &Problem) {
        if let Some(record) = self.laboratory.records().get_mut(&self.request_id) {
            record.end(State::Failed, Some(problem.clone()));
        }
    }

    /// Ends the request: a result that was taken whole has its receipt from now on.
    pub(crate) fn end(&mut self, ending: Ending) {
        self.is_over = true;
        // The place is free before the caller has the last byte.
        self.turn = None;
        let (state, code) = match ending {
            Ending::Whole => (State::Succeeded, None),
            Ending::Cut => (State::Failed, Some("ACC_EXD_WORKER_LOST")),
            Ending::Left => (State::Cancelled, Some("ACC_REC_CANCELLED")),
        };
        let was_running = match self.laboratory.records().get_mut(&self.request_id) {
            Some(record) => record.end(state, code.map(Problem::of)),
            None => self.operation != Operation::Query,
        };
        if ending == Ending::Left && was_running {
            self.laboratory.watch.cancelled(self.operation, self.since);
        }
    }
}

impl Drop for Course {
    fn drop(&mut self) {
        if !self.is_over {
            self.end(Ending::Left);
        }
    }
}
