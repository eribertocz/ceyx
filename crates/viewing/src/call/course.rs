//! The one loop of a call: it starts the queries, writes each answer as soon as it is ready, and leaves
//! nothing behind when it ends (CON-9.3, CON-9.5, CON-32).

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use ceyx_accipiter_client::ResultFormat;
use ceyx_arrow::ResultColumn;
use ceyx_contracts::error::Failure;
use ceyx_contracts::frames::{CallFrames, Frame, FrameRefusal, ResultHead, ResultTail};
use ceyx_planner::{PlannedRequest, QueryPosition};
use tokio::sync::OwnedSemaphorePermit;
use tokio::sync::mpsc::{Receiver, Sender, UnboundedReceiver, channel};
use tokio::task::{AbortHandle, JoinSet};

use super::answer::{Making, timing_of};
use super::asks::{AskCourse, Progress};
use super::columns::columns_of;
use super::context::CallContext;
use super::frames::{Over, Writing, out_of_order};
use super::query::{Entry, QueryEnd, QueryTask, QueryUse, Step};
use crate::failure::ViewingFailure;
use crate::opening::{CallPlace, Control};
use crate::sink::FrameSink;

/// The time of a whole call, its wait in the queue included (PRF-4.11).
const CALL_TIME: Duration = Duration::from_mins(2);

/// How long the last answers of a call at its time may still take to be written.
const LAST_ANSWERS: Duration = Duration::from_secs(10);

/// How many steps of the queries wait to be written: a slow browser slows the queries, and holds no
/// memory (CON-10.2).
const WAITING_STEPS: usize = 8;

/// A call accepted, which answers when it is run. Dropped, at any moment, it cancels in Accipiter the
/// queries it still has there, and takes the others off the queue (CON-9.5).
pub struct AcceptedCall {
    /// What its queries share.
    pub(super) context: Arc<CallContext>,
    /// Its asks, in the order of the request.
    pub(super) asks: Vec<AskCourse>,
    /// What it is told.
    pub(super) control: UnboundedReceiver<Control>,
    /// Its place among the calls of its opening.
    pub(super) place: CallPlace,
}

impl AcceptedCall {
    /// Answers every ask on `sink`, each as soon as it is ready and verified, until its `end`
    /// (CON-32). It returns once nothing of the call is left; it ends without `end` when the
    /// connection or the session ended.
    pub async fn run(self, sink: &dyn FrameSink) {
        let Self {
            context,
            asks,
            control,
            place,
        } = self;
        let Some(frames) = u32::try_from(asks.len()).ok().and_then(CallFrames::new) else {
            return;
        };
        let time = CALL_TIME.saturating_sub(context.since(context.received));
        let clock = Arc::clone(&context.ports.clock);
        let limits = (clock, time + LAST_ANSWERS);
        let mut course = Course {
            writing: Writing::new(sink, frames, control, limits),
            context,
            asks,
            tasks: JoinSet::new(),
            queries: BTreeMap::new(),
        };
        // Without its `end`, the browser knows that the call broke (CON-32.4).
        let _end = course.answered(time).await;
        course.tasks.shutdown().await;
        drop(place);
    }
}

/// A call while it runs.
struct Course<'a> {
    /// What its queries share.
    context: Arc<CallContext>,
    /// Its asks.
    asks: Vec<AskCourse>,
    /// Where its frames go.
    writing: Writing<'a>,
    /// Its queries, in course.
    tasks: JoinSet<()>,
    /// What stops each of them.
    queries: BTreeMap<QueryPosition, AbortHandle>,
}

/// What happened next in a call.
enum Next {
    /// An ask was cancelled.
    Cancelled(String),
    /// A query told something.
    Told(Step),
    /// Every query is over.
    AllOver,
    /// The call was silent.
    Silence,
    /// The time of the call passed.
    TimeOut,
}

impl Course<'_> {
    /// Answers every ask within `time`.
    async fn answered(&mut self, time: Duration) -> Result<(), Over> {
        let mut time_out = self.context.ports.clock.sleep(time);
        let (steps, mut told) = channel(WAITING_STEPS);
        self.start(&steps);
        drop(steps);
        for index in 0..self.asks.len() {
            self.answer_known(index).await?;
        }
        while self.asks.iter().any(|ask| !ask.is_settled) {
            let silence = self.writing.silence();
            let next = tokio::select! {
                biased;
                cancelled = self.writing.told() => Next::Cancelled(cancelled?),
                () = &mut time_out => Next::TimeOut,
                step = received(&mut told) => step,
                () = silence => Next::Silence,
            };
            match next {
                Next::Cancelled(ask) => self.cancel(&ask)?,
                Next::Told(step) => self.take(step).await?,
                Next::AllOver => self.fail_all(&Failure::internal().into()).await?,
                Next::Silence => self.writing.beat().await?,
                Next::TimeOut => self.fail_all(&ViewingFailure::timeout()).await?,
            }
        }
        self.writing.end().await
    }

    /// Starts the queries that some ask waits for, each in the queue of the person in the order of
    /// the plan (CON-9.3).
    fn start(&mut self, steps: &Sender<Step>) {
        let context = Arc::clone(&self.context);
        for (index, query) in context.plan.queries.iter().enumerate() {
            let position = QueryPosition(index);
            if !self.is_needed(position) {
                continue;
            }
            let r#use = self.use_of(position);
            let is_stream = matches!(&query.request, PlannedRequest::Query(query) if query.format == ResultFormat::Arrow);
            let entry = self.entry(is_stream.then_some(r#use.streams));
            let task = QueryTask {
                context: Arc::clone(&context),
                position,
                r#use,
                steps: steps.clone(),
            };
            let handle = self.tasks.spawn(task.run(entry));
            self.queries.insert(position, handle);
        }
    }

    /// How a query that fills `streams` streams, `None` for one that is not a stream, enters its
    /// queue: one that finds no place among the streams open at once waits outside.
    fn entry(&self, streams: Option<u32>) -> Entry {
        let places = streams
            .map(|streams| Arc::clone(&self.context.live.streams).try_acquire_many_owned(streams));
        match places.transpose() {
            Err(_) => Entry::AwaitsStream,
            Ok(places) => Entry::Joins(self.context.join(), places),
        }
    }

    /// Whether some ask waits for `query`.
    fn is_needed(&self, query: QueryPosition) -> bool {
        self.asks.iter().any(|ask| ask.waits_for(query))
    }

    /// What the asks use `query` for.
    fn use_of(&self, query: QueryPosition) -> QueryUse {
        let asks = self.asks.iter();
        let (mut streams, mut keeps_rows) = (0, false);
        for ask in asks.filter(|ask| ask.rows_of() == Some(query)) {
            streams += u32::from(ask.names.stream_part().is_some());
            keeps_rows |= matches!(&ask.progress, Progress::Running(answering) if !answering.calculations.is_empty());
        }
        QueryUse {
            streams,
            keeps_rows,
        }
    }

    /// Writes the answer of the ask `index` when it is known without a query.
    async fn answer_known(&mut self, index: usize) -> Result<(), Over> {
        let Some(ask) = self.asks.get(index) else {
            return Ok(());
        };
        let Progress::Known(known) = &ask.progress else {
            return Ok(());
        };
        let document = self.making(ask).known(known);
        let made = self.writing.frames.result(ask.position, &document);
        self.settle(index, made).await
    }

    /// What the answer of `ask` is made with, now.
    fn making<'a>(&'a self, ask: &'a AskCourse) -> Making<'a> {
        let context = &self.context;
        let total = context.since(context.received);
        let waited = ask.ends.values().map(|end| end.waited).max();
        let waited = if ask.pending.is_empty() {
            waited.unwrap_or_default()
        } else {
            total
        };
        Making {
            names: &ask.names,
            request_id: &context.reader.request_id,
            timing: timing_of(total, waited),
            calculations: &*context.ports.calculations,
            panel_type: ask.panel_type,
        }
    }

    /// Takes what a query told.
    async fn take(&mut self, step: Step) -> Result<(), Over> {
        match step {
            Step::Columns(query, columns, places) => self.open(query, &columns, places).await,
            Step::Rows(query, bytes) => {
                for index in self.receivers(query) {
                    if let Some(ask) = self.asks.get(index).filter(|ask| ask.is_open) {
                        let made = self.writing.frames.rows(ask.position, bytes.clone());
                        self.writing.write(made.map_err(out_of_order)?).await?;
                    }
                }
                Ok(())
            }
            Step::Ended(query, end) => {
                self.queries.remove(&query);
                self.ended(query, &Arc::from(end)).await
            }
        }
    }

    /// The asks whose rows are those of `query`.
    fn receivers(&self, query: QueryPosition) -> Vec<usize> {
        let asks = self.asks.iter().enumerate();
        asks.filter(|(_, ask)| ask.rows_of() == Some(query))
            .map(|(index, _)| index)
            .collect()
    }

    /// Writes the `head` of each ask whose rows are those of `query`, with one of `places` each.
    async fn open(
        &mut self,
        query: QueryPosition,
        found: &[ResultColumn],
        mut places: Option<OwnedSemaphorePermit>,
    ) -> Result<(), Over> {
        for index in self.receivers(query) {
            let Some(ask) = self.asks.get_mut(index) else {
                continue;
            };
            ask.place = places.as_mut().and_then(|places| places.split(1));
            let Progress::Running(answering) = &ask.progress else {
                continue;
            };
            let head = match (
                columns_of(&answering.columns, found),
                ask.names.panel.clone(),
                ask.names.stream_part(),
            ) {
                (Some(columns), Some(panel), Some(part)) => ResultHead {
                    ask: ask.names.ask.clone(),
                    panel,
                    part,
                    sequence: ask.names.sequence,
                    columns,
                },
                _ => {
                    self.fail(index, &Failure::internal().into()).await?;
                    continue;
                }
            };
            let made = self.writing.frames.head(ask.position, &head);
            ask.is_open = true;
            self.writing.write(made.map_err(out_of_order)?).await?;
        }
        Ok(())
    }

    /// Takes the `end` of `query`, and writes each answer that is whole with it.
    async fn ended(&mut self, query: QueryPosition, end: &Arc<QueryEnd>) -> Result<(), Over> {
        for index in 0..self.asks.len() {
            let Some(ask) = self.asks.get_mut(index).filter(|ask| ask.waits_for(query)) else {
                continue;
            };
            ask.pending.remove(&query);
            ask.ends.insert(query, Arc::clone(end));
            // Without its rows an ask has no answer, whatever its other queries say.
            let has_no_rows = end.outcome.is_err() && ask.rows_of() == Some(query);
            if ask.pending.is_empty() || has_no_rows {
                self.answer(index).await?;
            }
        }
        Ok(())
    }

    /// Writes the answer of the ask `index`, whose queries ended.
    async fn answer(&mut self, index: usize) -> Result<(), Over> {
        let Some(ask) = self.asks.get(index) else {
            return Ok(());
        };
        let Progress::Running(answering) = &ask.progress else {
            return Ok(());
        };
        let making = self.making(ask);
        let made = if ask.is_open {
            let tail = match making.tail(answering, &ask.ends) {
                Ok(verified) => ResultTail::Verified(Box::new(verified)),
                Err(error) => ResultTail::Failed {
                    error,
                    timing: making.timing.clone(),
                },
            };
            self.writing.frames.tail(ask.position, &tail)
        } else {
            let document = making.whole(answering, &ask.ends);
            self.writing.frames.result(ask.position, &document)
        };
        self.settle(index, made).await
    }

    /// Writes that the ask `index` failed with `failure`.
    async fn fail(&mut self, index: usize, failure: &ViewingFailure) -> Result<(), Over> {
        let Some(ask) = self.asks.get(index).filter(|ask| !ask.is_settled) else {
            return Ok(());
        };
        let making = self.making(ask);
        let made = if ask.is_open {
            let tail = ResultTail::Failed {
                error: Box::new(failure.document(making.request_id)),
                timing: making.timing.clone(),
            };
            self.writing.frames.tail(ask.position, &tail)
        } else {
            let document = making.failed(failure);
            self.writing.frames.result(ask.position, &document)
        };
        // A failure is short: what cannot be written now is out of its order.
        let made = made.map_err(out_of_order)?;
        self.close(index);
        self.writing.write(made).await
    }

    /// Writes that each ask still without answer failed with `failure`.
    async fn fail_all(&mut self, failure: &ViewingFailure) -> Result<(), Over> {
        // Nothing is asked for any more while the last answers are written.
        self.tasks.abort_all();
        for index in 0..self.asks.len() {
            self.fail(index, failure).await?;
        }
        Ok(())
    }

    /// Writes the last frames `made` of the ask `index`; an answer longer than a payload may be is a
    /// failure.
    async fn settle(
        &mut self,
        index: usize,
        made: Result<Vec<Frame>, FrameRefusal>,
    ) -> Result<(), Over> {
        match made {
            Ok(made) => {
                let written = self.writing.write(made).await;
                self.close(index);
                written
            }
            Err(FrameRefusal::TooLong) => self.fail(index, &Failure::internal().into()).await,
            Err(refusal) => Err(out_of_order(refusal)),
        }
    }

    /// Cancels the ask named `name`: no frame of it is written any more, and its queries that nobody
    /// else waits for are cancelled (CON-9.5, CON-32.2).
    fn cancel(&mut self, name: &str) -> Result<(), Over> {
        let mut asks = self.asks.iter();
        let found = asks.position(|ask| ask.names.ask == name && !ask.is_settled);
        if let Some(index) = found
            && let Some(ask) = self.asks.get(index)
        {
            let cancelled = self.writing.frames.cancel(ask.position);
            cancelled.map_err(out_of_order)?;
            self.close(index);
        }
        Ok(())
    }

    /// The ask `index` waits for nothing more: its place among the streams is given back, its results
    /// are let go, and so are the queries nobody else waits for.
    fn close(&mut self, index: usize) {
        if let Some(ask) = self.asks.get_mut(index) {
            ask.is_settled = true;
            ask.place = None;
            ask.ends.clear();
        }
        let asks = &self.asks;
        self.queries.retain(|query, handle| {
            let is_needed = asks.iter().any(|ask| ask.waits_for(*query));
            if !is_needed {
                handle.abort();
            }
            is_needed
        });
    }
}

/// What the queries tell next.
async fn received(told: &mut Receiver<Step>) -> Next {
    told.recv().await.map_or(Next::AllOver, Next::Told)
}
