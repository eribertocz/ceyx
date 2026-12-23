//! The opening of a store by a command that writes nothing to it before its own step: the
//! step `storage.folder` or `storage.credentials` (ADM-7.9).

use std::sync::Arc;

use ceyx_contracts::error::Failure;
use ceyx_storage::store::{FolderUse, NamedStore, ObjectStore, StoreOpening};

use crate::lines::Step;
use crate::reach::Reach;

/// The step that opens `named`: `storage.folder` for a local folder, `storage.credentials` for
/// object storage.
pub(crate) const fn opening_step(named: &NamedStore) -> Step {
    match named {
        NamedStore::Folder(_) => Step::StorageFolder,
        NamedStore::ObjectStorage(_) => Step::StorageCredentials,
    }
}

/// Opens the store `named` without writing to it: a local folder without the lock (STO-4.3),
/// object storage with its first credentials (STO-4.19).
///
/// # Errors
///
/// The failure of the step that opens the store.
pub(crate) async fn open_store(
    named: NamedStore,
    reach: &Reach<'_, '_>,
) -> Result<Arc<dyn ObjectStore>, Failure> {
    let http = match &named {
        NamedStore::Folder(_) => None,
        NamedStore::ObjectStorage(_) => Some(reach.http()?),
    };
    let mut opening = StoreOpening::new(
        named,
        Arc::clone(&reach.ports.clock),
        Arc::clone(&reach.ports.randomness),
        http,
    );
    if let Some(opened) = opening.open_folder(FolderUse::Command) {
        opened?;
    } else if let Some(obtaining) = opening.obtain_credentials(reach.ports.variable) {
        obtaining.await?;
    }
    opening.store().ok_or_else(Failure::internal)
}
