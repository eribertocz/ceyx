//! Work that takes the processor for long, done on a thread of its own so that the reads of
//! storage go on beside it and several such works run at once (STO-12.7).

use ceyx_contracts::error::Failure;

/// Runs `work` on a thread for blocking work, and gives its answer.
///
/// # Errors
///
/// The failure of `work`; [`Failure::internal`] when its thread ended without an answer.
pub(crate) async fn aside<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, Failure> + Send + 'static,
) -> Result<T, Failure> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|_| Failure::internal())?
}
