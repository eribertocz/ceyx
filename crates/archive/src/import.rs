//! Reading an imported file whole, under the limits of an import (EXP-7.4).

use std::io::{Cursor, Read};

use zip::ZipArchive;

use super::Entry;
use super::error::{ArchiveError, Refusal};
use super::read::failure_of;

/// The limits an imported file is read under (EXP-7.4): they count the bytes really expanded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImportLimits {
    /// The most bytes of all the members together, expanded.
    pub expanded: u64,
    /// The most members.
    pub members: usize,
}

/// The first bytes of a member that is itself an archive: ZIP (a local header, an empty
/// archive, a spanned one), gzip, 7z and RAR.
const ARCHIVE_STARTS: [&[u8]; 6] = [
    b"PK\x03\x04",
    b"PK\x05\x06",
    b"PK\x07\x08",
    b"\x1f\x8b",
    b"7z\xbc\xaf\x27\x1c",
    b"Rar!\x1a\x07",
];

/// Where the magic of a tar archive is, and what it holds.
const TAR_MAGIC: (usize, &[u8]) = (257, b"ustar");

/// Whether `bytes` are an archive of their own.
fn is_archive(bytes: &[u8]) -> bool {
    ARCHIVE_STARTS.iter().any(|start| bytes.starts_with(start))
        || bytes
            .get(TAR_MAGIC.0..TAR_MAGIC.0 + TAR_MAGIC.1.len())
            .is_some_and(|magic| magic == TAR_MAGIC.1)
}

/// Whether `name` stays inside the archive: relative, with `/` between its parts, none of them
/// empty, `.` or `..`, and no `\` or `:`.
fn is_inside(name: &str) -> bool {
    !name.is_empty()
        && !name.contains(['\\', ':', '\0'])
        && name
            .trim_end_matches('/')
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// Reads the imported file `bytes` whole and answers its members in their order, every
/// directory left out (EXP-7.4, EXP-7.7). Each member is expanded no further than the bytes
/// that remain within `limits.expanded` and one more, so reading stops at the limit.
///
/// ```
/// use std::io::Cursor;
///
/// use ceyx_archive::{ArchiveError, Entry, ImportLimits, Refusal, read_import, write_archive};
///
/// let entries = [Entry { name: "a.json".to_owned(), bytes: b"{}".to_vec() }];
/// let file = write_archive(Cursor::new(Vec::new()), &entries).unwrap().into_inner();
/// let read = |expanded| read_import(&file, ImportLimits { expanded, members: 1 });
/// assert_eq!(read(2).unwrap(), entries);
/// let too_large = ArchiveError::Refused { refusal: Refusal::TooLarge, entry: None };
/// assert_eq!(read(1), Err(too_large));
/// ```
///
/// # Errors
///
/// [`ArchiveError::Refused`] with [`Refusal::TooLarge`] over a limit; with [`Refusal::NotZip`]
/// when the file is not a ZIP file or is damaged; with the name of the member, when it is
/// encrypted ([`Refusal::Encrypted`]), a link ([`Refusal::Link`]), named outside the archive
/// ([`Refusal::Outside`]), an archive itself ([`Refusal::Nested`]), or of another size than it
/// declares ([`Refusal::SizeDiffers`]); with [`Refusal::DuplicateName`] when two members have
/// one name.
pub fn read_import(bytes: &[u8], limits: ImportLimits) -> Result<Vec<Entry>, ArchiveError> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(failure_of)?;
    if archive.len() > limits.members {
        return Err(ArchiveError::refused(Refusal::TooLarge));
    }
    if archive.has_duplicate_names() {
        return Err(ArchiveError::refused(Refusal::DuplicateName));
    }
    let mut remaining = limits.expanded;
    let mut entries = Vec::with_capacity(archive.len());
    for index in 0..archive.len() {
        let Some((name, declared)) = admitted(&archive, index)? else {
            continue;
        };
        let refused = |refusal| ArchiveError::refused_entry(refusal, &name);
        let file = archive.by_index(index).map_err(failure_of)?;
        let mut member = Vec::new();
        file.take(declared.min(remaining).saturating_add(1))
            .read_to_end(&mut member)
            .map_err(|error| failure_of(zip::result::ZipError::Io(error)))?;
        let read = u64::try_from(member.len()).map_err(|_| refused(Refusal::TooLarge))?;
        if read > remaining {
            return Err(ArchiveError::refused(Refusal::TooLarge));
        }
        if read != declared {
            return Err(refused(Refusal::SizeDiffers));
        }
        if is_archive(&member) {
            return Err(refused(Refusal::Nested));
        }
        remaining -= read;
        entries.push(Entry {
            name,
            bytes: member,
        });
    }
    Ok(entries)
}

/// The name and the declared size of the member numbered `index` of `archive`, from its
/// central header alone; `None` for a directory, which holds no bytes.
fn admitted(
    archive: &ZipArchive<Cursor<&[u8]>>,
    index: usize,
) -> Result<Option<(String, u64)>, ArchiveError> {
    let metadata = archive.metadata();
    let header = metadata.entry(index).map_err(failure_of)?;
    let name = header.name().map_err(failure_of)?.into_owned();
    let refusal = if !is_inside(&name) {
        Some(Refusal::Outside)
    } else if header.is_symlink() {
        Some(Refusal::Link)
    } else if header.encrypted() {
        Some(Refusal::Encrypted)
    } else if header.is_dir() {
        return Ok(None);
    } else {
        None
    };
    match refusal {
        Some(refusal) => Err(ArchiveError::refused_entry(refusal, &name)),
        None => Ok(Some((name, header.size()))),
    }
}
