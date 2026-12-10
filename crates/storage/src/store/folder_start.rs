//! The start of a local folder (STO-4.3, STO-4.9, STO-4.10): the canonical path, the trial,
//! the lock and the removal of temporary names. Every function blocks.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use ceyx_clock_and_randomness::Randomness;
use ceyx_contracts::error::Failure;

use super::CreateOutcome;
use super::failures::{folder_in_use, folder_unsupported, unavailable};
use super::folder_files::write_once;
use super::temporary_name::{is_temporary_name, random_hexadecimal};

/// The file whose lock a server holds (STO-4.11).
const LOCK_FILE: &str = ".ceyx-lock";

/// The start of the name of the trial file (STO-4.10).
const TRIAL_PREFIX: &str = ".ceyx-trial-";

/// The end of the second name of the trial file.
const TRIAL_LINK_SUFFIX: &str = "-link";

/// The canonical path of the directory `root`.
///
/// # Errors
///
/// `CYX_STO_FOLDER_UNSUPPORTED` when `root` does not exist or is not a directory.
pub(super) fn canonical_directory(root: &Path) -> Result<PathBuf, Failure> {
    let canonical = fs::canonicalize(root).map_err(|_| folder_unsupported())?;
    if canonical.is_dir() {
        Ok(canonical)
    } else {
        Err(folder_unsupported())
    }
}

/// Tries the folder `root` (STO-4.10): creates a trial file by the steps of STO-4.9, links it
/// under a second name, and removes both.
///
/// # Errors
///
/// `CYX_INTERNAL` when the randomness fails; `CYX_STO_FOLDER_UNSUPPORTED` when a step fails.
pub(super) fn try_folder(root: &Path, randomness: &dyn Randomness) -> Result<(), Failure> {
    let trial = format!("{TRIAL_PREFIX}{}", random_hexadecimal(randomness)?);
    let temporary_random = random_hexadecimal(randomness)?;
    let link = format!("{trial}{TRIAL_LINK_SUFFIX}");
    let tried = trial_steps(root, &trial, &link, &temporary_random);
    if tried.is_err() {
        for leftover in [&trial, &link] {
            let _ = fs::remove_file(root.join(leftover));
        }
    }
    tried.map_err(|_| folder_unsupported())
}

/// The steps of the trial, which stop at the first failure.
fn trial_steps(root: &Path, trial: &str, link: &str, temporary_random: &str) -> io::Result<()> {
    if write_once(root, trial, &[], temporary_random)? != CreateOutcome::Created {
        return Err(ErrorKind::AlreadyExists.into());
    }
    fs::hard_link(root.join(trial), root.join(link))?;
    fs::remove_file(root.join(link))?;
    fs::remove_file(root.join(trial))
}

/// Takes the exclusive lock of the folder `root` (STO-4.3), held while the file lives.
///
/// # Errors
///
/// `CYX_STO_FOLDER_IN_USE` when another holds it; `CYX_STO_FOLDER_UNSUPPORTED` when the lock
/// file cannot be opened or locked.
pub(super) fn take_lock(root: &Path) -> Result<File, Failure> {
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(root.join(LOCK_FILE))
        .map_err(|_| folder_unsupported())?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(folder_in_use()),
        Err(TryLockError::Error(_)) => Err(folder_unsupported()),
    }
}

/// Removes every file under `root` whose name has the form of a temporary name (STO-4.9).
///
/// # Errors
///
/// `CYX_STO_UNAVAILABLE` when a directory cannot be read or a file removed.
pub(super) fn remove_temporary_names(root: &Path) -> Result<(), Failure> {
    let mut waiting = vec![root.to_path_buf()];
    while let Some(directory) = waiting.pop() {
        for entry in fs::read_dir(&directory).map_err(|_| unavailable())? {
            let entry = entry.map_err(|_| unavailable())?;
            if entry.file_type().map_err(|_| unavailable())?.is_dir() {
                waiting.push(entry.path());
            } else if entry.file_name().to_str().is_some_and(is_temporary_name) {
                fs::remove_file(entry.path()).map_err(|_| unavailable())?;
            }
        }
    }
    Ok(())
}
