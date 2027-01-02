//! What a query of a panel call begins to write goes to its end (STO-3.17). A query is a task that its
//! call ends at any moment: when its ask is cancelled or answered, when the person goes away and when the
//! time of the call passes. Its writes are not its own: the record of a refused receipt is due whatever
//! happens to it (RCT-2.5), and the writers of the activity log, of the feed and of a session are shared.

use std::future::Future;

use ceyx_contracts::error::Failure;

use super::super::door::InCourse;
use super::super::shared::Shared;

/// Starts `work` at once on a task of its own, and gives what it answers. When this future is dropped,
/// polled or not, `work` goes on; the server waits for it when it stops, as for a request (ADM-8.6).
///
/// # Errors
///
/// The failure of `work`; [`Failure::internal`] when it broke.
pub(super) fn to_its_end<T: Send + 'static>(
    shared: &'static Shared,
    work: impl Future<Output = Result<T, Failure>> + Send + 'static,
) -> impl Future<Output = Result<T, Failure>> + Send {
    let in_course = InCourse::start(shared);
    let working = tokio::spawn(async move {
        let ended = work.await;
        drop(in_course);
        ended
    });
    async move { working.await.unwrap_or_else(|_| Err(Failure::internal())) }
}
