//! Writing an archive (STO-11.16).

use std::io::{Seek, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, System, ZipWriter};

use super::Entry;
use super::error::ArchiveError;

/// The permissions of every entry: a regular file readable by all, written by its owner. Set
/// for every entry, with the system Unix, so that the bytes never depend on the platform.
const ENTRY_PERMISSIONS: u32 = 0o644;

/// An archive being written, one entry at a time (STO-11.16, STO-11.17): of the entries added it
/// keeps only what the end of the file says of them, never their bytes.
///
/// ```
/// use std::io::Cursor;
///
/// use ceyx_archive::{ArchiveWriter, Entry, write_archive};
///
/// let mut writer = ArchiveWriter::new(Cursor::new(Vec::new()));
/// writer.add("a.json", b"{}").unwrap();
/// let written = writer.finish().unwrap().into_inner();
/// let entries = [Entry { name: "a.json".to_owned(), bytes: b"{}".to_vec() }];
/// let whole = write_archive(Cursor::new(Vec::new()), &entries).unwrap().into_inner();
/// assert_eq!(written, whole);
/// ```
pub struct ArchiveWriter<W: Write + Seek>(ZipWriter<W>);

impl<W: Write + Seek> ArchiveWriter<W> {
    /// An archive without entries yet, written to `writer`.
    ///
    /// ```
    /// use std::io::Cursor;
    ///
    /// use ceyx_archive::ArchiveWriter;
    ///
    /// let writer = ArchiveWriter::new(Cursor::new(Vec::new()));
    /// let empty = writer.finish().unwrap().into_inner();
    /// assert!(empty.starts_with(b"PK"), "an archive too");
    /// ```
    #[must_use]
    pub fn new(writer: W) -> Self {
        Self(ZipWriter::new(writer))
    }

    /// Writes the entry `name` holding `bytes` after those before it. The caller gives the entries
    /// in the order of their names.
    ///
    /// ```
    /// use std::io::Cursor;
    ///
    /// use ceyx_archive::ArchiveWriter;
    ///
    /// let mut writer = ArchiveWriter::new(Cursor::new(Vec::new()));
    /// assert!(writer.add("a.json", b"{}").is_ok());
    /// assert!(writer.add("a.json", b"{}").is_err(), "one entry of each name");
    /// ```
    ///
    /// # Errors
    ///
    /// [`ArchiveError::InputOutput`] when the writer fails, or the entry cannot be written, as one
    /// whose name another entry has.
    pub fn add(&mut self, name: &str, bytes: &[u8]) -> Result<(), ArchiveError> {
        let options = SimpleFileOptions::DEFAULT
            .compression_method(CompressionMethod::Stored)
            .last_modified_time(DateTime::DEFAULT)
            .system(System::Unix)
            .unix_permissions(ENTRY_PERMISSIONS);
        self.0
            .start_file(name, options)
            .map_err(|_| ArchiveError::InputOutput)?;
        self.0
            .write_all(bytes)
            .map_err(|_| ArchiveError::InputOutput)
    }

    /// Writes the end of the archive and answers the writer.
    ///
    /// ```
    /// use std::io::Cursor;
    ///
    /// use ceyx_archive::ArchiveWriter;
    ///
    /// let mut writer = ArchiveWriter::new(Cursor::new(Vec::new()));
    /// writer.add("a.json", b"{}").unwrap();
    /// let written = writer.finish().unwrap().into_inner();
    /// assert!(written.windows(2).any(|bytes| bytes == b"{}"), "stored as it is");
    /// ```
    ///
    /// # Errors
    ///
    /// [`ArchiveError::InputOutput`] when the writer fails.
    pub fn finish(self) -> Result<W, ArchiveError> {
        self.0.finish().map_err(|_| ArchiveError::InputOutput)
    }
}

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
    let mut archive = ArchiveWriter::new(writer);
    for entry in entries {
        archive.add(&entry.name, &entry.bytes)?;
    }
    archive.finish()
}
