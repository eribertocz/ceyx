//! The one `tokio` runtime of the current thread a command runs its storage steps on.

use std::future::Future;

/// Runs `work` to its end on a new runtime of the current thread, or answers `None` when the
/// runtime cannot be built.
pub(crate) fn on_current_thread<Work: Future>(work: Work) -> Option<Work::Output> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()
        .map(|runtime| runtime.block_on(work))
}
