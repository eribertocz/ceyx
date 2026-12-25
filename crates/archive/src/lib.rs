//! Archive (8.5, number 10): the door of `zip` (technology 9.2): archives written and read
//! under Ceyx's limits.
//!
//! [`write_archive`] writes entries, already in the order of their names, as one ZIP file whose
//! bytes depend only on the entries (STO-11.16, ENG-4.1): every entry stored without
//! compression, dated 1980-01-01 00:00:00, without extra field or comment; no archive comment
//! and no entry for a directory. [`read_archive`] reads one back whole under the limits its
//! caller gives, and refuses with an [`ArchiveError`] what a restore refuses (STO-11.18).
//! [`ArchiveWriter`] and [`ArchiveReader`] do the same one entry at a time, for an archive larger
//! than the memory (STO-11.17).
//! [`read_import`] reads an imported dashboard file, stored or deflated, under the limits of
//! EXP-7.4, and refuses what an import refuses. No other module of Ceyx uses `zip`.

mod error;
mod import;
mod read;
mod write;

pub use error::{ArchiveError, Refusal};
pub use import::{ImportLimits, read_import};
pub use read::{ArchiveReader, read_archive};
pub use write::{ArchiveWriter, write_archive};

/// One entry of an archive: the name of an object and its bytes (STO-11.16).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The name of the entry.
    pub name: String,
    /// The bytes of the entry.
    pub bytes: Vec<u8>,
}

#[cfg(test)]
mod tests;
