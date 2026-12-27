//! The tests of the store (STO-1, STO-4), one file per part.

mod configured;
mod credential_values;
mod credentials_rig;
mod folder;
mod folder_start;
mod instance_role;
mod name;
mod network_share;
mod proof;
mod read_only;
mod renewal;
mod requests_counted;
mod s3_clock;
mod s3_create;
mod s3_list;
mod s3_location;
mod s3_neighbor;
mod s3_read;
mod s3_signature;
mod telemetry;
mod web_identity;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ceyx_clock_and_randomness::{Randomness, ScriptedRandomness};
use ceyx_contracts::error::{Failure, RetryAfterSeconds};

use super::{FolderUse, LocalFolder, ObjectName};

/// A folder under the temporary directory, named by the process and the number of its test,
/// removed when dropped.
pub(super) struct TestFolder(PathBuf);

impl TestFolder {
    /// A new, empty folder for the test numbered `number`.
    pub(super) fn new(number: u32) -> Self {
        let path = std::env::temp_dir().join(format!(
            "ceyx-storage-store-{}-{number}",
            std::process::id()
        ));
        if path.exists() {
            std::fs::remove_dir_all(&path).unwrap();
        }
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    /// The path of the folder.
    pub(super) fn path(&self) -> &Path {
        &self.0
    }

    /// The names of every file under the folder, relative and joined by `/`, sorted.
    pub(super) fn files(&self) -> Vec<String> {
        let mut found = Vec::new();
        let mut waiting = vec![self.0.clone()];
        while let Some(directory) = waiting.pop() {
            for entry in std::fs::read_dir(&directory).unwrap() {
                let entry = entry.unwrap();
                if entry.file_type().unwrap().is_dir() {
                    waiting.push(entry.path());
                } else {
                    let relative = entry.path().strip_prefix(&self.0).unwrap().to_owned();
                    let parts: Vec<String> = relative
                        .components()
                        .map(|part| part.as_os_str().to_string_lossy().into_owned())
                        .collect();
                    found.push(parts.join("/"));
                }
            }
        }
        found.sort();
        found
    }
}

impl Drop for TestFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Randomness with enough scripted bytes for every test of a folder, all different in turn.
pub(super) fn randomness() -> Arc<dyn Randomness> {
    let bytes = (0..16_384_u32)
        .map(|index| u8::try_from(index % 251).unwrap())
        .collect();
    Arc::new(ScriptedRandomness::new(bytes))
}

/// The folder at `path`, opened for `folder_use`.
pub(super) fn open(path: &Path, folder_use: FolderUse) -> LocalFolder {
    LocalFolder::open(path, randomness(), folder_use).unwrap()
}

/// The name `text`.
pub(super) fn name(text: &str) -> ObjectName {
    ObjectName::new(text).unwrap()
}

/// The code and the wait of `failure`.
pub(super) fn code_and_wait(failure: &Failure) -> (&'static str, Option<u32>) {
    (
        failure.code_text(),
        failure.retry_after_seconds().map(RetryAfterSeconds::get),
    )
}
