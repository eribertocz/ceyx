//! Leaving the feed (STO-7.8): "leaving" ends the writer of the feed, which the routes borrow
//! for the life of the process, so another writer takes its place, over a store that keeps
//! nothing. A turn of Maintenance still under way may write its notice there: it is lost, as
//! when the server stops in the middle (STO-7.4).

use ceyx_contracts::error::Failure;
use ceyx_http_server::CURRENT_VERSION;
use ceyx_storage::feed::{FeedWriter, Version};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};
use tokio::sync::Mutex;

use super::shared::Shared;

/// A store that keeps nothing: every create succeeds, every read is absent.
struct KeepsNothing;

impl ObjectStore for KeepsNothing {
    fn create<'a>(&'a self, _: &'a ObjectName, _: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async { Ok(CreateOutcome::Created) })
    }

    fn read<'a>(&'a self, _: &'a ObjectName, _: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async { Ok(ReadOutcome::Absent) })
    }

    fn list<'a>(&'a self, _: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async { Ok(Vec::new()) })
    }

    fn delete<'a>(&'a self, _: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async { Ok(()) })
    }
}

/// Writes "leaving" as the last record of `feed` (STO-7.8).
///
/// # Errors
///
/// The failures of [`FeedWriter::leave`].
pub(super) async fn leave(
    shared: &Shared,
    feed: &Mutex<FeedWriter<'static>>,
) -> Result<(), Failure> {
    let spare = FeedWriter::start(
        &KeepsNothing,
        shared.clock,
        shared.randomness,
        Version::from(CURRENT_VERSION),
    )
    .await?;
    let feed = std::mem::replace(&mut *feed.lock().await, spare);
    feed.leave().await
}
