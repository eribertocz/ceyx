//! Reading many objects at once (STO-5.16, STO-12.7): the reads of a list go together, a few
//! dozen in flight, and their answers are given in the order of the list, so what they build
//! does not depend on which one answered first (ENG-4.1). The files of the browser application are
//! written in the same way at the start of a server (CON-59.3): what is said here of a read holds
//! for such a write.

use std::collections::VecDeque;
use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::task::{Context, Poll};

use ceyx_contracts::error::Failure;

/// The most reads in flight at once, unless the caller says fewer.
const MOST_AT_ONCE: usize = 64;

/// The most reads started whose answer was not given: those in flight, and the answers that
/// wait for one before them.
const MOST_STARTED: usize = 4 * MOST_AT_ONCE;

/// A read of a list, or a write.
pub type ReadFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, Failure>> + Send + 'a>>;

/// A read started.
enum Slot<'a, T> {
    /// It is in flight.
    Reading(ReadFuture<'a, T>),
    /// It answered.
    Answered(Result<T, Failure>),
}

/// The reads of a list, made several at once.
pub struct Several<'a, T, R> {
    /// The reads not started.
    waiting: R,
    /// The reads started, in the order of the list.
    started: VecDeque<Slot<'a, T>>,
    /// How many of them are in flight.
    in_flight: usize,
    /// The most in flight at once.
    most_at_once: usize,
    /// The most started whose answer was not given.
    most_started: usize,
}

impl<'a, T, R: Iterator<Item = ReadFuture<'a, T>>> Several<'a, T, R> {
    /// The reads `reads`, none started.
    pub fn new(reads: R) -> Self {
        Self {
            waiting: reads,
            started: VecDeque::new(),
            in_flight: 0,
            most_at_once: MOST_AT_ONCE,
            most_started: MOST_STARTED,
        }
    }

    /// The reads `reads`, none started, at most `most` of them started whose answer was not
    /// given: so what they hold in memory has a bound. At least one is started.
    pub fn at_most(most: usize, reads: R) -> Self {
        let most = most.max(1);
        Self {
            most_at_once: most,
            most_started: most,
            ..Self::new(reads)
        }
    }

    /// The answer of the next read of the list, or `None` after the last. The reads after it go
    /// on; those still in flight when this is dropped are given up.
    pub async fn next(&mut self) -> Option<Result<T, Failure>> {
        poll_fn(|context| self.poll_next(context)).await
    }

    /// Gives the first answer of the list when it is there; otherwise polls the reads in flight
    /// and starts others in place of those that answered.
    fn poll_next(&mut self, context: &mut Context<'_>) -> Poll<Option<Result<T, Failure>>> {
        let mut polled = 0;
        loop {
            match self.started.pop_front() {
                Some(Slot::Answered(answer)) => return Poll::Ready(Some(answer)),
                Some(reading) => self.started.push_front(reading),
                None => {}
            }
            self.start();
            if self.started.is_empty() {
                return Poll::Ready(None);
            }
            if polled == self.started.len() {
                return Poll::Pending;
            }
            for slot in self.started.iter_mut().skip(polled) {
                if let Slot::Reading(read) = slot
                    && let Poll::Ready(answer) = read.as_mut().poll(context)
                {
                    *slot = Slot::Answered(answer);
                    self.in_flight -= 1;
                }
            }
            polled = self.started.len();
        }
    }

    /// Starts reads while there is room for them.
    fn start(&mut self) {
        while self.in_flight < self.most_at_once && self.started.len() < self.most_started {
            let Some(read) = self.waiting.next() else {
                return;
            };
            self.started.push_back(Slot::Reading(read));
            self.in_flight += 1;
        }
    }
}
