//! An archive open on its file, read as a store one object at a time, so that it is checked by the
//! same reads as a store and never held in memory (STO-3.1, STO-3.7, STO-11.17).

use std::collections::BTreeMap;
use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use ceyx_archive::{ArchiveError, ArchiveReader, Entry};
use ceyx_contracts::error::Failure;

use super::ArchiveFailure;
use super::names::limit_of;
use crate::store::{
    CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture, corrupt, unavailable,
};

/// The most objects a backup or a restore reads or writes at once. Each may be in memory twice, as
/// it was read and as it is sent, so at most 16 objects are held (STO-11.17).
pub(super) const OBJECTS_AT_ONCE: usize = 8;

/// The objects of an archive, by name: sorted (STO-3.6), each read from the file when it is asked
/// for. Read only: a create or a delete is a defect of the caller.
pub(super) struct ArchiveObjects {
    /// The file.
    file: Mutex<ArchiveReader<BufReader<File>>>,
    /// The number of the entry of each object, for those already named.
    entries: BTreeMap<ObjectName, usize>,
}

impl ArchiveObjects {
    /// The archive of `path`, its entries not read yet.
    ///
    /// # Errors
    ///
    /// `CYX_STO_ARCHIVE_INVALID` when the file is not a ZIP file, or two entries have one name;
    /// `CYX_STO_UNAVAILABLE` when it cannot be opened or read.
    pub(super) fn open(path: &Path) -> Result<Self, ArchiveFailure> {
        let file = File::open(path).map_err(|_| ArchiveFailure::unnamed(unavailable()))?;
        let file = ArchiveReader::open(BufReader::new(file)).map_err(failure_of)?;
        Ok(Self {
            file: Mutex::new(file),
            entries: BTreeMap::new(),
        })
    }

    /// How many entries it has.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock is broken.
    pub(super) fn count(&self) -> Result<usize, ArchiveFailure> {
        let file = self.lock().map_err(ArchiveFailure::unnamed)?;
        Ok(file.count())
    }

    /// The entry numbered `index` in the order of the file, under the limit of its name.
    ///
    /// # Errors
    ///
    /// `CYX_STO_ARCHIVE_INVALID` with the name of the entry when it is refused (STO-11.18);
    /// `CYX_STO_UNAVAILABLE` when the file cannot be read.
    pub(super) fn entry(&self, index: usize) -> Result<Entry, ArchiveFailure> {
        let mut file = self.lock().map_err(ArchiveFailure::unnamed)?;
        file.read(index, limit_of).map_err(failure_of)
    }

    /// Names `name` the object of the entry numbered `index`.
    pub(super) fn name(&mut self, name: ObjectName, index: usize) {
        self.entries.insert(name, index);
    }

    /// The names of the objects, sorted.
    pub(super) fn names(&self) -> impl Iterator<Item = &ObjectName> {
        self.entries.keys()
    }

    /// The bytes of `name`, read from the file again.
    ///
    /// # Errors
    ///
    /// `CYX_STO_ARCHIVE_INVALID` with the name when the archive holds no such object, or no longer
    /// does; `CYX_STO_UNAVAILABLE` when the file cannot be read.
    pub(super) fn bytes(&self, name: &ObjectName) -> Result<Vec<u8>, ArchiveFailure> {
        let entry = match self.entries.get(name) {
            Some(index) => self.entry(*index)?,
            None => return Err(ArchiveFailure::invalid(Some(name.as_str()))),
        };
        if entry.name != name.as_str() {
            return Err(ArchiveFailure::invalid(Some(name.as_str())));
        }
        Ok(entry.bytes)
    }

    /// The file, locked.
    fn lock(&self) -> Result<MutexGuard<'_, ArchiveReader<BufReader<File>>>, Failure> {
        self.file.lock().map_err(|_| Failure::internal())
    }
}

/// How many objects are named: nothing of what they hold.
impl fmt::Debug for ArchiveObjects {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "ArchiveObjects({})", self.entries.len())
    }
}

/// The failure of the error `error` of the archive.
fn failure_of(error: ArchiveError) -> ArchiveFailure {
    match error {
        ArchiveError::Refused { entry, .. } => ArchiveFailure::invalid(entry.as_deref()),
        ArchiveError::InputOutput => ArchiveFailure::unnamed(unavailable()),
    }
}

impl ObjectStore for ArchiveObjects {
    fn create<'a>(&'a self, _: &'a ObjectName, _: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async { Err(Failure::internal()) })
    }

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            if !self.entries.contains_key(name) {
                return Ok(ReadOutcome::Absent);
            }
            let bytes = self.bytes(name).map_err(|failed| failed.failure)?;
            if u64::try_from(bytes.len()).map_or(true, |length| length > maximum_bytes) {
                return Err(corrupt());
            }
            Ok(ReadOutcome::Found(bytes))
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            Ok(self
                .names()
                .filter(|name| name.as_str().starts_with(prefix))
                .cloned()
                .collect())
        })
    }

    fn delete<'a>(&'a self, _: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async { Err(Failure::internal()) })
    }
}
