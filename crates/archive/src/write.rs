//! Writing an archive (STO-11.16).

use std::io::{Seek, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, System, ZipWriter};

use super::Entry;
use super::error::ArchiveError;

/// The permissions of every entry: a regular file readable by all, written by its owner. Set
/// for every entry, with the system Unix, so that the bytes never depend on the platform.
const ENTRY_PERMISSIONS: u32 = 0o644;

/// Writes `entries`, in the order given, as one ZIP file to `writer` and answers the writer
/// (STO-11.16): each entry stored without compression, with the modification time
/// 1980-01-01 00:00:00, no extra field and no comment; no archive comment and no entry for a
/// directory. The same entries give the same bytes on every platform (ENG-4.1). The caller
/// gives the entries in the order of their names.
///
/// ```
/// use std::io::Cursor;
///
/// use ceyx_archive::{Entry, read_archive, write_archive};
///
/// let entries = [Entry { name: "a.json".to_owned(), bytes: b"{}".to_vec() }];
/// let write = || write_archive(Cursor::new(Vec::new()), &entries).unwrap().into_inner();
/// assert_eq!(write(), write());
/// assert_eq!(read_archive(Cursor::new(write()), |_| 2).unwrap(), entries);
/// ```
///
/// # Errors
///
/// [`ArchiveError::InputOutput`] when the writer fails, or an entry cannot be written, as one
/// whose name another entry has.
pub fn write_archive<W: Write + Seek>(writer: W, entries: &[Entry]) -> Result<W, ArchiveError> {
    let options = SimpleFileOptions::DEFAULT
        .compression_method(CompressionMethod::Stored)
        .last_modified_time(DateTime::DEFAULT)
        .system(System::Unix)
        .unix_permissions(ENTRY_PERMISSIONS);
    let mut zip = ZipWriter::new(writer);
    for entry in entries {
        zip.start_file(entry.name.as_str(), options)
            .map_err(|_| ArchiveError::InputOutput)?;
        zip.write_all(&entry.bytes)
            .map_err(|_| ArchiveError::InputOutput)?;
    }
    zip.finish().map_err(|_| ArchiveError::InputOutput)
}
