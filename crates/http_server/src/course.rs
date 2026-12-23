//! The requests in course of one connection (STO-3.17, CON-29.13). Each one runs on a task of its
//! own, so that it goes to its end when the client closes the connection, resets the request or
//! stops waiting: only its answer is lost. A connection has a bounded number of them, those left
//! included, and the next ones wait; its place among the open connections is held until the last
//! one ends. So a client that asks and leaves makes no work without limit.

use std::future::Future;
use std::sync::Arc;

use tokio::sync::{OwnedSemaphorePermit, Semaphore};

/// The most requests of one connection in course at once, those left included (STO-3.17).
pub(crate) const REQUESTS_IN_COURSE: usize = 100;

/// What the requests of one connection share. Every request holds a copy.
#[derive(Clone)]
pub(crate) struct Courses {
    /// One permit for each request that may be in course.
    requests: Arc<Semaphore>,
    /// The place of the connection among the open ones, given back when the connection and all
    /// its requests ended.
    place: Arc<OwnedSemaphorePermit>,
}

impl Courses {
    /// The requests of the connection that holds `place`: none yet.
    pub(crate) fn new(place: OwnedSemaphorePermit) -> Self {
        Self {
            requests: Arc::new(Semaphore::new(REQUESTS_IN_COURSE)),
            place: Arc::new(place),
        }
    }

    /// Runs `request` to its end on a task of its own, once fewer than [`REQUESTS_IN_COURSE`]
    /// are in course, and gives what it answered, or `None` when it broke. When this future is
    /// dropped, `request` goes on if it had begun, and never begins if it was waiting.
    pub(crate) async fn run<T: Send + 'static>(
        self,
        request: impl Future<Output = T> + Send + 'static,
    ) -> Option<T> {
        let Self { requests, place } = self;
        let permit = requests.acquire_owned().await.ok()?;
        let course = tokio::spawn(async move {
            let _held = (permit, place);
            request.await
        });
        course.await.ok()
    }
}
