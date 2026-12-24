//! The data written in memory, copied to the store the times are measured on.

use std::sync::Arc;

use ceyx_contracts::error::Failure;
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::memory_store::MemoryStore;

/// The most objects copied at once.
const COPIED_AT_ONCE: usize = 64;

/// The sends of an object at most, after answers that are not clear (STO-3.8).
const MOST_SENDS: usize = 3;

/// The objects a copy leaves out, as a restored archive does (STO-11.16): the feeds of the
/// server that wrote the data, which is gone.
const LEFT_OUT: [&str; 2] = ["feeds/", "registry/"];

/// Creates the object `name` holding `bytes` in `store`.
async fn create(store: &dyn ObjectStore, name: &str, bytes: Vec<u8>) -> Result<(), Failure> {
    let name = ObjectName::new(name)?;
    for _ in 0..MOST_SENDS {
        if store.create(&name, bytes.clone()).await? != CreateOutcome::Unclear {
            return Ok(());
        }
    }
    Err(Failure::internal())
}

/// Copies what `written` holds to `store`, many objects at once.
///
/// # Errors
///
/// The failure of the store.
pub(crate) async fn copy(
    written: &MemoryStore,
    store: &Arc<dyn ObjectStore>,
) -> Result<(), Failure> {
    let room = Arc::new(Semaphore::new(COPIED_AT_ONCE));
    let mut copies = JoinSet::new();
    for (name, bytes) in written.take()? {
        if LEFT_OUT.iter().any(|left| name.starts_with(left)) {
            continue;
        }
        let place = Arc::clone(&room).acquire_owned().await;
        let place = place.map_err(|_| Failure::internal())?;
        let store = Arc::clone(store);
        copies.spawn(async move {
            let _place = place;
            create(&*store, &name, bytes).await
        });
        while let Some(copied) = copies.try_join_next() {
            copied.map_err(|_| Failure::internal())??;
        }
    }
    while let Some(copied) = copies.join_next().await {
        copied.map_err(|_| Failure::internal())??;
    }
    Ok(())
}
