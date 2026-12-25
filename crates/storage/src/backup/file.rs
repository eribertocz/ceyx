//! Writing the archive of a backup beside its path, verified, then renamed (STO-11.17).

use std::ffi::OsString;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use ceyx_archive::ArchiveWriter;
use ceyx_contracts::error::{ErrorCode, Failure};

use super::cut::{Cut, cut_of};
use super::verify::verify_archive;
use super::{ArchiveCounts, ArchiveFailure};
use crate::store::{ObjectStore, unavailable};

/// What follows the path in the name of the file written before the rename (STO-11.17).
const PARTIAL_SUFFIX: &str = ".partial";

/// The name of the archive of a backup made into a folder (REL-4.3).
const FOLDER_ARCHIVE: &str = "ceyx-backup.zip";

/// The path of the archive of a backup in `folder` (REL-4.3).
#[must_use]
pub fn archive_in(folder: &Path) -> PathBuf {
    folder.join(FOLDER_ARCHIVE)
}

/// Backs up `store` to the file `path` (STO-11.4, STO-11.9, STO-11.17) and answers what the
/// archive holds. It refuses a path where a file exists before it reads the store. It makes
/// the consistent cut of the store, writes it as one archive (STO-11.16), a few objects at a time
/// and never the whole in memory (STO-11.17), to the file `path` followed by `.partial`, reads that file back and verifies it as a restore does, then renames
/// it to `path`. On a failure after the `.partial` file is created it is removed: no file is
/// left at the path. It writes nothing to the store and registers no feed identity.
///
/// # Errors
///
/// `CYX_STO_ARCHIVE_EXISTS` when a file exists at `path`; the failures of the cut
/// (`CYX_STO_CORRUPT` with the object name, or the failure of the store); the failures of
/// the verification; `CYX_STO_UNAVAILABLE` when a file cannot be created, written or renamed.
pub async fn backup_store(
    store: &dyn ObjectStore,
    path: &Path,
) -> Result<ArchiveCounts, ArchiveFailure> {
    if std::fs::symlink_metadata(path).is_ok() {
        return Err(ArchiveFailure::unnamed(Failure::new(
            ErrorCode::STO_ARCHIVE_EXISTS,
        )));
    }
    let cut = cut_of(store).await?;
    let partial = partial_path(path);
    let file = File::create(&partial).map_err(|_| ArchiveFailure::unnamed(unavailable()))?;
    let finished = finish(store, &cut, file, (&partial, path)).await;
    if finished.is_err() {
        // A failure to remove the `.partial` file changes nothing of the failure answered.
        let _ = std::fs::remove_file(&partial);
    }
    finished
}

/// Writes the objects of `cut` to `file`, a few at a time, verifies it and renames it: from the
/// first of `paths` to the second.
async fn finish(
    store: &dyn ObjectStore,
    cut: &Cut,
    file: File,
    (partial, path): (&Path, &Path),
) -> Result<ArchiveCounts, ArchiveFailure> {
    let unavailable_failure = |_| ArchiveFailure::unnamed(unavailable());
    let refused = |_| ArchiveFailure::unnamed(unavailable());
    let mut archive = ArchiveWriter::new(BufWriter::new(file));
    cut.copy(store, |object, bytes| {
        archive.add(object.as_str(), &bytes).map_err(refused)
    })
    .await?;
    let mut writer = archive.finish().map_err(refused)?;
    writer.flush().map_err(unavailable_failure)?;
    let file = writer
        .into_inner()
        .map_err(|_| ArchiveFailure::unnamed(unavailable()))?;
    file.sync_all().map_err(unavailable_failure)?;
    drop(file);
    let counts = verify_archive(partial).await?.counts();
    std::fs::rename(partial, path).map_err(unavailable_failure)?;
    Ok(counts)
}

/// The path `path` followed by `.partial`.
fn partial_path(path: &Path) -> PathBuf {
    let mut text = OsString::from(path.as_os_str());
    text.push(PARTIAL_SUFFIX);
    PathBuf::from(text)
}
