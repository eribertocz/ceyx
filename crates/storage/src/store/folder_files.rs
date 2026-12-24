//! The file work of the operations of a local folder (STO-4.9, STO-4.11, STO-4.12). Every
//! function blocks: the folder calls them inside `spawn_blocking`.

use std::fs::{self, File, Metadata, OpenOptions};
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

/// The directories of the object `name` under `root`, from the root down, and the last segment
/// of the name.
fn directories_of<'name>(root: &Path, name: &'name ObjectName) -> (Vec<PathBuf>, &'name str) {
    let (directories, file_name) = match name.as_str().rsplit_once('/') {
        Some((directories, file_name)) => (Some(directories), file_name),
        None => (None, name.as_str()),
    };
    let mut paths = Vec::new();
    let mut path = root.to_path_buf();
    for segment in directories
        .into_iter()
        .flat_map(|directories| directories.split('/'))
    {
        path = path.join(segment);
        paths.push(path.clone());
    }
    (paths, file_name)
}

/// The metadata of `path` itself, never of what a link points to; `None` when it does not
/// exist. Called only once every directory above `path` is known to be one.
///
/// # Errors
///
/// `CYX_STO_UNAVAILABLE` when the metadata cannot be read.
fn metadata_of(path: &Path) -> Result<Option<Metadata>, Failure> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(_) => Err(unavailable()),
    }
}

/// Makes each missing directory of `directories`, from the root down, and flushes its parent
/// right after (STO-4.9). A directory that exists is left as it is.
///
/// # Errors
///
/// `CYX_INTERNAL` when one of them is a file (STO-4.11); `CYX_STO_UNAVAILABLE` when one cannot
/// be read, made or flushed.
fn make_directories(root: &Path, directories: &[PathBuf]) -> Result<(), Failure> {
    let mut parent = root;
    for directory in directories {
        match metadata_of(directory)? {
            Some(metadata) if metadata.is_dir() => {}
            Some(_) => return Err(Failure::internal()),
            None => make_directory(parent, directory)?,
        }
        parent = directory;
    }
    Ok(())
}

/// Makes `directory`, found missing, in `parent`, and flushes `parent`. Another write may have
/// made it meanwhile: that is no failure, and `parent` is flushed all the same, for the other
/// write may not have done it yet (STO-4.9).
///
/// # Errors
///
/// `CYX_INTERNAL` when what was made meanwhile is a file (STO-4.11); `CYX_STO_UNAVAILABLE` when
/// it cannot be made, read or flushed.
fn make_directory(parent: &Path, directory: &Path) -> Result<(), Failure> {
    match fs::create_dir(directory) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            if !metadata_of(directory)?.is_some_and(|metadata| metadata.is_dir()) {
                return Err(Failure::internal());
            }
        }
        Err(_) => return Err(unavailable()),
    }
    sync_directory(parent).map_err(|_| unavailable())
}

/// Creates the object `name` under `root` with `body` (STO-4.9).
///
/// # Errors
///
/// `CYX_INTERNAL` when the randomness fails, when the name is a directory or when one of its
/// directories is a file (STO-4.11); `CYX_STO_UNAVAILABLE` on a failure before the link.
pub(super) fn create_object(
    root: &Path,
    name: &ObjectName,
    body: &[u8],
    randomness: &dyn Randomness,
) -> Result<CreateOutcome, Failure> {
    let (directories, file_name) = directories_of(root, name);
    let random = random_hexadecimal(randomness)?;
    make_directories(root, &directories)?;
    let directory = directories.last().map_or(root, PathBuf::as_path);
    if metadata_of(&directory.join(file_name))?.is_some_and(|metadata| metadata.is_dir()) {
        return Err(Failure::internal());
    }
    write_once(directory, file_name, body, &random).map_err(|_| unavailable())
}

/// What the steps of a create did, up to the first that failed (STO-4.9).
enum CreateSteps {
    /// Writing or flushing the temporary file failed; the link was not tried.
    TemporaryFailed(io::Error),
    /// The link failed: the final name exists, or another reason.
    LinkFailed(io::Error),
    /// The link succeeded; then the directory was flushed, or not.
    Linked {
        /// The flush of the directory.
        flushed: io::Result<()>,
    },
}

/// The answer of a create from its `steps` and the removal of its temporary name, `removed`
/// (STO-3.8, STO-4.9). A failed removal changes the answer only after a successful link.
///
/// # Errors
///
/// The error of the temporary file, or of a link that failed for a reason other than an
/// existing final name.
fn create_answer(steps: CreateSteps, removed: io::Result<()>) -> io::Result<CreateOutcome> {
    match steps {
        CreateSteps::LinkFailed(error) if error.kind() == ErrorKind::AlreadyExists => {
            Ok(CreateOutcome::Exists)
        }
        CreateSteps::TemporaryFailed(error) | CreateSteps::LinkFailed(error) => Err(error),
        CreateSteps::Linked { flushed } => match flushed.and(removed) {
            Ok(()) => Ok(CreateOutcome::Created),
            Err(_) => Ok(CreateOutcome::Unclear),
        },
    }
}

/// Writes `body` as the file `file_name` of `directory` by the steps of STO-4.9, through the
/// temporary name made of `random`. The temporary name is removed in every case.
///
/// # Errors
///
/// A failure before the link; a final name that exists is not one: it answers `Exists`, and a
/// failure after the link answers `Unclear`.
pub(super) fn write_once(
    directory: &Path,
    file_name: &str,
    body: &[u8],
    random: &str,
) -> io::Result<CreateOutcome> {
    let temporary = directory.join(temporary_name(file_name, random));
    let steps = match write_temporary(&temporary, body) {
        Err(error) => CreateSteps::TemporaryFailed(error),
        Ok(()) => match fs::hard_link(&temporary, directory.join(file_name)) {
            Err(error) => CreateSteps::LinkFailed(error),
            Ok(()) => CreateSteps::Linked {
                flushed: sync_directory(directory),
            },
        },
    };
    create_answer(steps, fs::remove_file(&temporary))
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
/// `CYX_STO_CORRUPT` when the object is larger than `maximum_bytes`; `CYX_INTERNAL` when the
/// name is a directory or when one of its directories is a file (STO-4.11);
/// `CYX_STO_UNAVAILABLE` on any other failure.
pub(super) fn read_object(
    root: &Path,
    name: &ObjectName,
    maximum_bytes: u64,
) -> Result<ReadOutcome, Failure> {
    let (directories, file_name) = directories_of(root, name);
    for directory in &directories {
        match metadata_of(directory)? {
            Some(metadata) if metadata.is_dir() => {}
            Some(_) => return Err(Failure::internal()),
            None => return Ok(ReadOutcome::Absent),
        }
    }
    let path = directories
        .last()
        .map_or(root, PathBuf::as_path)
        .join(file_name);
    let Some(metadata) = metadata_of(&path)? else {
        return Ok(ReadOutcome::Absent);
    };
    if metadata.is_dir() {
        return Err(Failure::internal());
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

/// The directory under `root` that holds every object whose name starts with `prefix`, the one
/// its last `/` ends, and that part of the prefix; `None` when there is no such directory, or
/// when no name starts so. The directories beside it, one for each item of the library, are not
/// read.
///
/// # Errors
///
/// `CYX_STO_UNAVAILABLE` when a directory cannot be read.
fn directory_of_prefix(root: &Path, prefix: &str) -> Result<Option<(PathBuf, String)>, Failure> {
    let Some((path, _)) = prefix.rsplit_once('/') else {
        return Ok(Some((root.to_path_buf(), String::new())));
    };
    if ObjectName::new(path).is_err() {
        return Ok(None);
    }
    let mut directory = root.to_path_buf();
    for segment in path.split('/') {
        directory.push(segment);
        if !metadata_of(&directory)?.is_some_and(|metadata| metadata.is_dir()) {
            return Ok(None);
        }
    }
    Ok(Some((directory, format!("{path}/"))))
}

/// The names of the objects under `root` that start with `prefix`, sorted. Entries whose name
/// starts with `.` are skipped, and so are files whose path is not a name.
///
/// # Errors
///
/// `CYX_STO_UNAVAILABLE` when a directory cannot be read.
pub(super) fn list_objects(root: &Path, prefix: &str) -> Result<Vec<ObjectName>, Failure> {
    let mut names = Vec::new();
    let mut waiting: Vec<_> = directory_of_prefix(root, prefix)?.into_iter().collect();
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
                if directory_path.starts_with(prefix) {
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

#[cfg(test)]
mod tests {
    use std::io::{self, ErrorKind};
    use std::{fs, process};

    use ceyx_contracts::error::Failure;

    use super::{CreateSteps, create_answer, directory_of_prefix, make_directory};
    use crate::store::CreateOutcome;
    use crate::store::failures::unavailable;

    /// A failure of input or output of `kind`.
    fn failed(kind: ErrorKind) -> io::Error {
        io::Error::from(kind)
    }

    #[test]
    fn sto_3_8_sto_4_9_the_answer_of_a_create_follows_its_steps() {
        let temporary = create_answer(
            CreateSteps::TemporaryFailed(failed(ErrorKind::Other)),
            Ok(()),
        );
        assert_eq!(temporary.unwrap_err().kind(), ErrorKind::Other);
        let exists = create_answer(
            CreateSteps::LinkFailed(failed(ErrorKind::AlreadyExists)),
            Ok(()),
        );
        assert_eq!(exists.unwrap(), CreateOutcome::Exists);
        let link = create_answer(
            CreateSteps::LinkFailed(failed(ErrorKind::PermissionDenied)),
            Ok(()),
        );
        assert_eq!(link.unwrap_err().kind(), ErrorKind::PermissionDenied);
        let created = create_answer(CreateSteps::Linked { flushed: Ok(()) }, Ok(()));
        assert_eq!(created.unwrap(), CreateOutcome::Created);
        let not_flushed = create_answer(
            CreateSteps::Linked {
                flushed: Err(failed(ErrorKind::Other)),
            },
            Ok(()),
        );
        assert_eq!(not_flushed.unwrap(), CreateOutcome::Unclear);
        let not_removed = create_answer(
            CreateSteps::Linked { flushed: Ok(()) },
            Err(failed(ErrorKind::Other)),
        );
        assert_eq!(not_removed.unwrap(), CreateOutcome::Unclear);
    }

    #[test]
    fn sto_4_9_sto_4_11_a_directory_another_write_made_meanwhile_is_no_failure_and_a_file_is() {
        let parent = std::env::temp_dir().join(format!("ceyx-made-meanwhile-{}", process::id()));
        fs::create_dir_all(&parent).unwrap();
        let directory = parent.join("made");
        make_directory(&parent, &directory).unwrap();
        make_directory(&parent, &directory).unwrap();
        let file = parent.join("file");
        fs::write(&file, []).unwrap();
        let refused = make_directory(&parent, &file).unwrap_err();
        assert_eq!(refused, Failure::internal());
        let missing = make_directory(&parent, &parent.join("no").join("parent")).unwrap_err();
        assert_eq!(missing, unavailable());
        fs::remove_dir_all(&parent).unwrap();
    }

    #[test]
    fn prf_8_4_a_list_begins_at_the_directory_of_its_prefix_never_beside_it() {
        let root = std::env::temp_dir().join(format!("ceyx-of-prefix-{}", process::id()));
        let item = root.join("entries").join("e_1");
        fs::create_dir_all(&item).unwrap();
        fs::create_dir_all(root.join(".hidden")).unwrap();
        fs::write(root.join("file"), []).unwrap();
        let of = |prefix: &str| directory_of_prefix(&root, prefix).unwrap();
        for (prefix, directory, path) in [
            ("", &root, ""),
            ("ent", &root, ""),
            ("entries/e_", &root.join("entries"), "entries/"),
            ("entries/e_1/", &item, "entries/e_1/"),
            ("entries/e_1/0000", &item, "entries/e_1/"),
        ] {
            assert_eq!(of(prefix), Some((directory.clone(), path.to_owned())));
        }
        for prefix in ["entries/e_2/", "file/", ".hidden/", "../", "/", "entries//"] {
            assert_eq!(of(prefix), None, "{prefix}");
        }
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn sto_3_8_a_link_that_found_the_name_answers_exists_even_when_the_removal_fails() {
        let answer = create_answer(
            CreateSteps::LinkFailed(failed(ErrorKind::AlreadyExists)),
            Err(failed(ErrorKind::Other)),
        );
        assert_eq!(answer.unwrap(), CreateOutcome::Exists);
    }
}
