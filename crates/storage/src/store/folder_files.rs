//! The file work of the operations of a local folder (STO-4.9, STO-4.11, STO-4.12). Every
//! function blocks: the folder calls them inside `spawn_blocking`.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

use ceyx_clock_and_randomness::Randomness;
use ceyx_contracts::error::Failure;

use super::failures::{corrupt, unavailable};
use super::name::ObjectName;
use super::temporary_name::{random_hexadecimal, temporary_name};
use super::{CreateOutcome, ReadOutcome};

/// `relative`, a path of segments separated by `/`, under `root`.
fn under(root: &Path, relative: &str) -> PathBuf {
    relative
        .split('/')
        .fold(root.to_path_buf(), |path, segment| path.join(segment))
}

/// Whether `error` says that a path, or one of its directories, does not exist.
fn is_missing(error: &io::Error) -> bool {
    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
}

/// Creates the object `name` under `root` with `body` (STO-4.9).
///
/// # Errors
///
/// `CYX_INTERNAL` when the randomness fails; `CYX_STO_UNAVAILABLE` on any other failure.
pub(super) fn create_object(
    root: &Path,
    name: &ObjectName,
    body: &[u8],
    randomness: &dyn Randomness,
) -> Result<CreateOutcome, Failure> {
    let (directory, file_name) = match name.as_str().rsplit_once('/') {
        Some((directories, file_name)) => (under(root, directories), file_name),
        None => (root.to_path_buf(), name.as_str()),
    };
    let random = random_hexadecimal(randomness)?;
    fs::create_dir_all(&directory).map_err(|_| unavailable())?;
    write_once(&directory, file_name, body, &random).map_err(|_| unavailable())
}

/// Writes `body` as the file `file_name` of `directory` by the steps of STO-4.9, through the
/// temporary name made of `random`. The temporary name is removed in every case.
///
/// # Errors
///
/// The first error of a step; a final name that exists is not one: it answers `Exists`.
pub(super) fn write_once(
    directory: &Path,
    file_name: &str,
    body: &[u8],
    random: &str,
) -> io::Result<CreateOutcome> {
    let temporary = directory.join(temporary_name(file_name, random));
    let outcome = write_temporary(&temporary, body).and_then(|()| {
        match fs::hard_link(&temporary, directory.join(file_name)) {
            Ok(()) => sync_directory(directory).map(|()| CreateOutcome::Created),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(CreateOutcome::Exists),
            Err(error) => Err(error),
        }
    });
    let removed = fs::remove_file(&temporary);
    let outcome = outcome?;
    removed?;
    Ok(outcome)
}

/// Writes `body` to the new file `path` and flushes it to disk.
fn write_temporary(path: &Path, body: &[u8]) -> io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(body)?;
    file.sync_all()
}

/// Flushes the directory `directory` to disk. On Windows the standard library cannot open a
/// directory, and NTFS journals the link: nothing is done (STO-4.11).
fn sync_directory(directory: &Path) -> io::Result<()> {
    if cfg!(windows) {
        return Ok(());
    }
    File::open(directory)?.sync_all()
}

/// Reads the object `name` under `root`, of at most `maximum_bytes` (STO-4.12).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the object is larger than `maximum_bytes`; `CYX_STO_UNAVAILABLE` on
/// any other failure.
pub(super) fn read_object(
    root: &Path,
    name: &ObjectName,
    maximum_bytes: u64,
) -> Result<ReadOutcome, Failure> {
    let path = under(root, name.as_str());
    let metadata = match fs::metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if is_missing(&error) => return Ok(ReadOutcome::Absent),
        Err(_) => return Err(unavailable()),
    };
    if metadata.is_dir() {
        return Ok(ReadOutcome::Absent);
    }
    if metadata.len() > maximum_bytes {
        return Err(corrupt());
    }
    let mut body = Vec::new();
    File::open(&path)
        .and_then(|file| {
            file.take(maximum_bytes.saturating_add(1))
                .read_to_end(&mut body)
        })
        .map_err(|_| unavailable())?;
    let length = u64::try_from(body.len()).map_err(|_| corrupt())?;
    if length > maximum_bytes {
        return Err(corrupt());
    }
    Ok(ReadOutcome::Found(body))
}

/// Deletes the object `name` under `root`; an absent object is success. Its directories stay.
///
/// # Errors
///
/// `CYX_STO_UNAVAILABLE` when the file cannot be removed.
pub(super) fn delete_object(root: &Path, name: &ObjectName) -> Result<(), Failure> {
    match fs::remove_file(under(root, name.as_str())) {
        Ok(()) => Ok(()),
        Err(error) if is_missing(&error) => Ok(()),
        Err(_) => Err(unavailable()),
    }
}

/// The names of the objects under `root` that start with `prefix`, sorted. Entries whose name
/// starts with `.` are skipped, and so are files whose path is not a name.
///
/// # Errors
///
/// `CYX_STO_UNAVAILABLE` when a directory cannot be read.
pub(super) fn list_objects(root: &Path, prefix: &str) -> Result<Vec<ObjectName>, Failure> {
    let mut names = Vec::new();
    let mut waiting = vec![(root.to_path_buf(), String::new())];
    while let Some((directory, relative)) = waiting.pop() {
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if is_missing(&error) => continue,
            Err(_) => return Err(unavailable()),
        };
        for entry in entries {
            let entry = entry.map_err(|_| unavailable())?;
            let Some(file_name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if file_name.starts_with('.') {
                continue;
            }
            let path = format!("{relative}{file_name}");
            if entry.file_type().map_err(|_| unavailable())?.is_dir() {
                let directory_path = format!("{path}/");
                if directory_path.starts_with(prefix) || prefix.starts_with(&directory_path) {
                    waiting.push((entry.path(), directory_path));
                }
            } else if path.starts_with(prefix)
                && let Ok(name) = ObjectName::new(&path)
            {
                names.push(name);
            }
        }
    }
    names.sort();
    Ok(names)
}
