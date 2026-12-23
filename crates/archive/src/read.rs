//! Reading an archive under limits (STO-11.18), whole or one entry at a time.

use std::io::{ErrorKind, Read, Seek};

use zip::result::ZipError;
use zip::{CompressionMethod, ZipArchive};

use super::Entry;
use super::error::{ArchiveError, Refusal};

/// An archive open to be read one entry at a time (STO-11.17, STO-11.18): it keeps only what the
/// end of the file says of the entries, never their bytes.
///
/// ```
/// use std::io::Cursor;
///
/// use ceyx_archive::{ArchiveReader, ArchiveWriter};
///
/// let mut writer = ArchiveWriter::new(Cursor::new(Vec::new()));
/// writer.add("a.json", b"{}").unwrap();
/// let mut reader = ArchiveReader::open(writer.finish().unwrap()).unwrap();
/// assert_eq!(reader.count(), 1);
/// let entry = reader.read(0, |_| 2).unwrap();
/// assert_eq!((entry.name.as_str(), entry.bytes.as_slice()), ("a.json", &b"{}"[..]));
/// ```
pub struct ArchiveReader<R>(ZipArchive<R>);

impl<R: Read + Seek> ArchiveReader<R> {
    /// The ZIP file of `reader`, whose entries are not read yet.
    ///
    /// ```
    /// use std::io::Cursor;
    ///
    /// use ceyx_archive::{ArchiveError, ArchiveReader, Refusal};
    ///
    /// let refused = ArchiveError::Refused { refusal: Refusal::NotZip, entry: None };
    /// assert_eq!(ArchiveReader::open(Cursor::new(b"notes")).err(), Some(refused));
    /// ```
    ///
    /// # Errors
    ///
    /// [`ArchiveError::Refused`] when the file is not a ZIP file or its end is damaged
    /// ([`Refusal::NotZip`]), or when two entries have one name; [`ArchiveError::InputOutput`]
    /// when the reader fails.
    pub fn open(reader: R) -> Result<Self, ArchiveError> {
        let archive = ZipArchive::new(reader).map_err(failure_of)?;
        if archive.has_duplicate_names() {
            return Err(ArchiveError::refused(Refusal::DuplicateName));
        }
        Ok(Self(archive))
    }

    /// How many entries it has.
    ///
    /// ```
    /// use std::io::Cursor;
    ///
    /// use ceyx_archive::{ArchiveReader, ArchiveWriter};
    ///
    /// let empty = ArchiveWriter::new(Cursor::new(Vec::new())).finish().unwrap();
    /// assert_eq!(ArchiveReader::open(empty).unwrap().count(), 0);
    /// ```
    #[must_use]
    pub fn count(&self) -> usize {
        self.0.len()
    }

    /// The entry numbered `index`, from 0, in the order of the file, checked against its CRC-32.
    /// `limit_of` gives the most bytes of the entry of its name: a larger one is refused before
    /// its bytes are read, and its bytes are never read beyond the limit.
    ///
    /// ```
    /// use std::io::Cursor;
    ///
    /// use ceyx_archive::{ArchiveError, ArchiveReader, ArchiveWriter, Refusal};
    ///
    /// let mut writer = ArchiveWriter::new(Cursor::new(Vec::new()));
    /// writer.add("a.json", b"{}").unwrap();
    /// let mut reader = ArchiveReader::open(writer.finish().unwrap()).unwrap();
    /// assert_eq!(reader.read(0, |_| 2).unwrap().bytes, b"{}");
    /// let entry = Some("a.json".to_owned());
    /// let too_large = ArchiveError::Refused { refusal: Refusal::TooLarge, entry };
    /// assert_eq!(reader.read(0, |_| 1), Err(too_large));
    /// ```
    ///
    /// # Errors
    ///
    /// [`ArchiveError::Refused`] with the name of the entry when it is compressed, encrypted, a
    /// directory or larger than its limit, or when it is damaged ([`Refusal::NotZip`]);
    /// [`ArchiveError::InputOutput`] when the reader fails.
    pub fn read(
        &mut self,
        index: usize,
        limit_of: impl Fn(&str) -> u64,
    ) -> Result<Entry, ArchiveError> {
        let (name, limit) = admitted(&self.0, index, &limit_of)?;
        let bytes =
            read_entry(&mut self.0, index, limit).map_err(|error| with_entry(error, &name))?;
        Ok(Entry { name, bytes })
    }
}

/// Reads the ZIP file of `reader` whole and answers its entries in their order (STO-11.18).
/// `limit_of` gives the most bytes of the entry of each name; an entry whose size is above it
/// is refused before its bytes are read, and its bytes are never read beyond it.
///
/// ```
/// use std::io::Cursor;
///
/// use ceyx_archive::{ArchiveError, Entry, Refusal, read_archive, write_archive};
///
/// let entries = [Entry { name: "a.json".to_owned(), bytes: b"{}".to_vec() }];
/// let file = write_archive(Cursor::new(Vec::new()), &entries).unwrap();
/// assert_eq!(read_archive(file.clone(), |_| 2).unwrap(), entries);
/// let too_large =
///     ArchiveError::Refused { refusal: Refusal::TooLarge, entry: Some("a.json".to_owned()) };
/// assert_eq!(read_archive(file, |_| 1), Err(too_large));
/// ```
///
/// # Errors
///
/// [`ArchiveError::Refused`] when the file is not a ZIP file or is damaged
/// ([`Refusal::NotZip`]), when two entries have one name, and, with the name of the entry,
/// when an entry is compressed, encrypted, a directory or larger than its limit;
/// [`ArchiveError::InputOutput`] when the reader fails.
pub fn read_archive<R: Read + Seek>(
    reader: R,
    limit_of: impl Fn(&str) -> u64,
) -> Result<Vec<Entry>, ArchiveError> {
    let mut archive = ArchiveReader::open(reader)?;
    (0..archive.count())
        .map(|index| archive.read(index, &limit_of))
        .collect()
}

/// The name of the entry numbered `index` of `archive` and its limit, from its central header
/// alone, when it is stored, not encrypted, not a directory and within its limit.
fn admitted<R: Read + Seek>(
    archive: &ZipArchive<R>,
    index: usize,
    limit_of: &impl Fn(&str) -> u64,
) -> Result<(String, u64), ArchiveError> {
    let metadata = archive.metadata();
    let header = metadata.entry(index).map_err(failure_of)?;
    let name = header.name().map_err(failure_of)?.into_owned();
    let limit = limit_of(&name);
    let refusal = if header.is_dir() {
        Some(Refusal::Directory)
    } else if header.encrypted() {
        Some(Refusal::Encrypted)
    } else if header.compression() != CompressionMethod::Stored {
        Some(Refusal::Compressed)
    } else if header.size() > limit {
        Some(Refusal::TooLarge)
    } else {
        None
    };
    match refusal {
        Some(refusal) => Err(ArchiveError::refused_entry(refusal, &name)),
        None => Ok((name, limit)),
    }
}

/// The bytes of the entry numbered `index` of `archive`, checked against its CRC-32, read no
/// further than `limit` and one byte more.
fn read_entry<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    index: usize,
    limit: u64,
) -> Result<Vec<u8>, ArchiveError> {
    let file = archive.by_index(index).map_err(failure_of)?;
    let mut bytes = Vec::new();
    file.take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|error| failure_of(ZipError::Io(error)))?;
    if u64::try_from(bytes.len()).map_or(true, |length| length > limit) {
        return Err(ArchiveError::refused(Refusal::TooLarge));
    }
    Ok(bytes)
}

/// `error` with the name `name` when it is a refusal of no one entry.
fn with_entry(error: ArchiveError, name: &str) -> ArchiveError {
    match error {
        ArchiveError::Refused {
            refusal,
            entry: None,
        } => ArchiveError::refused_entry(refusal, name),
        other => other,
    }
}

/// The failure of the error `error` of `zip`: a failure of the reader itself is
/// [`ArchiveError::InputOutput`]; anything else is a file that is not a ZIP file or is damaged.
pub(crate) fn failure_of(error: ZipError) -> ArchiveError {
    match error {
        ZipError::Io(error)
            if !matches!(
                error.kind(),
                ErrorKind::InvalidData | ErrorKind::UnexpectedEof
            ) =>
        {
            ArchiveError::InputOutput
        }
        _ => ArchiveError::refused(Refusal::NotZip),
    }
}
