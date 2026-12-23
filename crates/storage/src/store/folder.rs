//! The local folder: a store on a directory of the server (STO-4.3, STO-4.9 to STO-4.11).

use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ceyx_clock_and_randomness::Randomness;
use ceyx_contracts::error::{ErrorClass, Failure};
use ceyx_telemetry::{Outcome, StorageOperation};

use super::failures::unavailable;
use super::folder_files::{create_object, delete_object, list_objects, read_object};
use super::folder_start::{canonical_directory, remove_temporary_names, take_lock, try_folder};
use super::network_share::refuse_network_share;
use super::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture, StoreTelemetry};

/// Who opens a folder (STO-4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FolderUse {
    /// `ceyx serve`: takes the lock and removes the temporary names left by a stop.
    Server,
    /// Another command: takes no lock and removes nothing at start.
    Command,
}

/// A store on a local folder.
pub struct LocalFolder {
    /// The canonical path of the folder.
    root: PathBuf,
    /// The randomness of the temporary names.
    randomness: Arc<dyn Randomness>,
    /// Where its requests are counted.
    telemetry: StoreTelemetry,
    /// The file whose lock a server holds until the folder is dropped.
    _lock: Option<File>,
}

impl LocalFolder {
    /// Opens the folder `root` for `folder_use`: the canonical path, the network share check
    /// and the trial (STO-4.10), then for a server the lock (STO-4.3) and the removal of
    /// temporary names (STO-4.9). It blocks.
    ///
    /// # Errors
    ///
    /// `CYX_STO_FOLDER_UNSUPPORTED` when `root` is not a directory, is on a network share or
    /// fails the trial; `CYX_STO_FOLDER_IN_USE` when another server holds the lock;
    /// `CYX_STO_UNAVAILABLE` when a temporary name cannot be removed; `CYX_INTERNAL` when the
    /// randomness fails.
    pub fn open(
        root: &Path,
        randomness: Arc<dyn Randomness>,
        folder_use: FolderUse,
    ) -> Result<Self, Failure> {
        let root = canonical_directory(root)?;
        refuse_network_share(&root)?;
        try_folder(&root, randomness.as_ref())?;
        let lock = match folder_use {
            FolderUse::Server => {
                let lock = take_lock(&root)?;
                remove_temporary_names(&root)?;
                Some(lock)
            }
            FolderUse::Command => None,
        };
        Ok(Self {
            root,
            randomness,
            telemetry: StoreTelemetry::default(),
            _lock: lock,
        })
    }
}

impl LocalFolder {
    /// Runs `work`, one request of `operation`, inside `spawn_blocking`, and counts it; a failed
    /// join is `CYX_STO_UNAVAILABLE`.
    fn blocking<T: Send + 'static>(
        &self,
        operation: StorageOperation,
        work: impl FnOnce() -> Result<T, Failure> + Send + 'static,
        is_clear: fn(&T) -> bool,
    ) -> StoreFuture<'_, T> {
        let request = async move {
            tokio::task::spawn_blocking(work)
                .await
                .map_err(|_| unavailable())?
        };
        Box::pin(
            self.telemetry
                .measured(operation, request, move |answer| match answer {
                    Ok(answer) if is_clear(answer) => Outcome::Ok,
                    Ok(_) => Outcome::Error(ErrorClass::Unavailable),
                    Err(failure) => Outcome::Error(failure.class()),
                }),
        )
    }
}

/// Whether the answer of a create is clear (STO-3.8).
fn is_clear_create(answer: &CreateOutcome) -> bool {
    *answer != CreateOutcome::Unclear
}

impl ObjectStore for LocalFolder {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        let (root, name, randomness) = (self.root.clone(), name.clone(), self.randomness.clone());
        let work = move || create_object(&root, &name, &body, randomness.as_ref());
        self.blocking(StorageOperation::Create, work, is_clear_create)
    }

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        let (root, name) = (self.root.clone(), name.clone());
        let work = move || read_object(&root, &name, maximum_bytes);
        self.blocking(StorageOperation::Read, work, |_| true)
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        let (root, prefix) = (self.root.clone(), prefix.to_owned());
        let work = move || list_objects(&root, &prefix);
        self.blocking(StorageOperation::List, work, |_| true)
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        let (root, name) = (self.root.clone(), name.clone());
        let work = move || delete_object(&root, &name);
        self.blocking(StorageOperation::Delete, work, |()| true)
    }
    fn telemetry(&self) -> Option<&StoreTelemetry> {
        Some(&self.telemetry)
    }
}
