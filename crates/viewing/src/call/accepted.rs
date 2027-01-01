//! A call that passed what refuses it whole, and what it leaves when it ends: nothing (CON-9.5).

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use ceyx_contracts::frames::CallFrames;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::task::JoinSet;

use super::asks::AskCourse;
use super::context::CallContext;
use super::course::Course;
use super::frames::Writing;
use crate::opening::{CallPlace, Control};
use crate::sink::FrameSink;

/// The time of a whole call, its wait in the queue included (PRF-4.11).
const CALL_TIME: Duration = Duration::from_mins(2);

/// How long the last answers of a call at its time may still take to be written, and the records its
/// queries began after them.
const LAST_ANSWERS: Duration = Duration::from_secs(10);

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
        let context = &course.context;
        let clock = &*context.ports.clock;
        context.recording.ended(clock, LAST_ANSWERS).await;
    }
}
