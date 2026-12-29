//! The body of an answer: its parts, what happens in the middle, and what is told when it ends
//! or the caller leaves it.

use std::collections::VecDeque;
use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use hyper::body::{Body, Bytes, Frame, SizeHint};
use tokio::time::{Sleep, sleep};

use crate::case::Middle;

/// The bytes of one frame.
const FRAME: usize = 64 * 1_024;

/// The time the first half of an answer has to leave before it is cut.
const BEFORE_CUT: Duration = Duration::from_millis(50);

/// A part of a body.
enum Part {
    /// Bytes.
    Data(Bytes),
    /// Nothing, for a time.
    Wait(Duration),
    /// The end, too early.
    Cut,
}

/// How a body ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ending {
    /// The caller took all of it.
    Whole,
    /// The case cut it.
    Cut,
    /// The caller left before its end.
    Left,
}

/// What is told when a body ends.
type Told = Box<dyn FnOnce(Ending) + Send>;

/// What ends when the answer must stop.
type Stop = Pin<Box<dyn Future<Output = ()> + Send>>;

/// The body of an answer.
pub(crate) struct AnswerBody {
    /// What is left.
    parts: VecDeque<Part>,
    /// The bytes the answer says are left; unknown when it is a stream.
    left: Option<u64>,
    /// The wait in course.
    waiting: Option<Pin<Box<Sleep>>>,
    /// What to tell at the end.
    told: Option<Told>,
    /// What stops it where it is, without its end.
    stop: Option<Stop>,
}

impl AnswerBody {
    /// A body of `parts`, whose length the answer states when it `is_whole`.
    pub(crate) fn new(parts: Vec<Bytes>, is_whole: bool) -> Self {
        let length: usize = parts.iter().map(Bytes::len).sum();
        Self {
            parts: parts
                .into_iter()
                .filter(|part| !part.is_empty())
                .map(Part::Data)
                .collect(),
            left: is_whole.then_some(length as u64),
            waiting: None,
            told: None,
            stop: None,
        }
    }

    /// The body, in the middle of which `middle` happens.
    pub(crate) fn with(mut self, middle: Middle) -> Self {
        let data: Vec<Bytes> = self
            .parts
            .drain(..)
            .filter_map(|part| match part {
                Part::Data(bytes) => Some(bytes),
                Part::Wait(_) | Part::Cut => None,
            })
            .collect();
        let mut left = data.iter().map(Bytes::len).sum::<usize>() / 2;
        let (mut first, mut second) = (Vec::new(), Vec::new());
        for mut bytes in data {
            let taken = left.min(bytes.len());
            left -= taken;
            first.push(Part::Data(bytes.split_to(taken)));
            second.push(Part::Data(bytes));
        }
        self.parts.extend(first);
        match middle {
            Middle::Cut => self.parts.extend([Part::Wait(BEFORE_CUT), Part::Cut]),
            Middle::Silence(time) => {
                self.parts.push_back(Part::Wait(time));
                self.parts.extend(second);
            }
        }
        self.parts
            .retain(|part| !matches!(part, Part::Data(bytes) if bytes.is_empty()));
        self
    }

    /// The body, which tells `told` how it ended.
    pub(crate) fn telling(mut self, told: impl FnOnce(Ending) + Send + 'static) -> Self {
        self.told = Some(Box::new(told));
        self
    }

    /// The body, which stops where it is, without its end, when `stop` ends.
    pub(crate) fn until(mut self, stop: impl Future<Output = ()> + Send + 'static) -> Self {
        self.stop = Some(Box::pin(stop));
        self
    }

    /// Tells that the body ended, once.
    fn tell(&mut self, ending: Ending) {
        if let Some(told) = self.told.take() {
            told(ending);
        }
    }
}

impl Body for AnswerBody {
    type Data = Bytes;
    type Error = io::Error;

    fn poll_frame(
        self: Pin<&mut Self>,
        context: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, io::Error>>> {
        let body = self.get_mut();
        if let Some(stop) = &mut body.stop
            && stop.as_mut().poll(context).is_ready()
        {
            body.stop = None;
            body.parts.clear();
            body.tell(Ending::Cut);
            return Poll::Ready(Some(Err(io::ErrorKind::ConnectionAborted.into())));
        }
        loop {
            if let Some(waiting) = &mut body.waiting {
                if waiting.as_mut().poll(context).is_pending() {
                    return Poll::Pending;
                }
                body.waiting = None;
            }
            match body.parts.pop_front() {
                None => {
                    body.tell(Ending::Whole);
                    return Poll::Ready(None);
                }
                Some(Part::Wait(time)) => body.waiting = Some(Box::pin(sleep(time))),
                Some(Part::Cut) => {
                    body.tell(Ending::Cut);
                    return Poll::Ready(Some(Err(io::ErrorKind::ConnectionAborted.into())));
                }
                Some(Part::Data(mut bytes)) => {
                    let frame = bytes.split_to(FRAME.min(bytes.len()));
                    body.left = body.left.map(|left| left - frame.len() as u64);
                    if !bytes.is_empty() {
                        body.parts.push_front(Part::Data(bytes));
                    } else if body.parts.is_empty() {
                        // Told before the caller has the last byte, who may ask for the receipt.
                        body.stop = None;
                        body.tell(Ending::Whole);
                    }
                    return Poll::Ready(Some(Ok(Frame::data(frame))));
                }
            }
        }
    }

    fn is_end_stream(&self) -> bool {
        self.parts.is_empty() && self.waiting.is_none()
    }

    fn size_hint(&self) -> SizeHint {
        self.left
            .map_or_else(SizeHint::default, SizeHint::with_exact)
    }
}

impl Drop for AnswerBody {
    fn drop(&mut self) {
        // A body without a part is over before anyone reads it.
        let is_over = self.parts.is_empty() && self.waiting.is_none();
        self.tell(if is_over { Ending::Whole } else { Ending::Left });
    }
}
