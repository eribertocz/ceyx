//! The requests in course of one connection (STO-3.17, CON-29.13). Each one runs on a task of its
//! own, so that it goes to its end when the client closes the connection, resets the request or
//! stops waiting: only its answer is lost. A connection has a bounded number of them, those left
//! included, and the next ones wait; its place among the open connections is held until the last
//! one ends. So a client that asks and leaves makes no work without limit. A download is in course
//! until it ends: what writes it runs on the same task, and its answer holds its place until it is
//! written or closed (CON-67.7).

use std::future::Future;
use std::sync::Arc;

use tokio::sync::{OwnedSemaphorePermit, Semaphore, oneshot};

use crate::request::Answer;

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
    /// are in course, and gives what it answered, or `None` when it broke, with its place for a
    /// download, which holds it while it is written. When this future is dropped, `request` goes on
    /// if it had begun, and never begins if it was waiting; a download ends there.
    pub(crate) async fn run(
        self,
        request: impl Future<Output = Answer> + Send + 'static,
    ) -> Option<(Answer, Option<Course>)> {
        let Self { requests, place } = self;
        let permit = requests.acquire_owned().await.ok()?;
        let course = Course {
            _held: Arc::new((permit, place)),
        };
        let (told, answered) = oneshot::channel();
        tokio::spawn(async move {
            let mut answer = request.await;
            let work = answer.work.take();
            let held = work.as_ref().map(|_| course.clone());
            // Nobody receives the answer of a client that left: it is dropped, and closes here.
            drop(told.send((answer, held)));
            if let Some(work) = work {
                work.run().await;
            }
            drop(course);
        });
        answered.await.ok()
    }
}

/// The place of one request among those of its connection, given back when every copy is dropped.
#[derive(Clone, Debug)]
pub(crate) struct Course {
    /// The permit of the request, and the place of its connection.
    _held: Arc<(OwnedSemaphorePermit, Arc<OwnedSemaphorePermit>)>,
}
