//! The failures of writing and reading an archive.

/// Why an archive is refused (STO-11.18, EXP-7.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The file is not a ZIP file, or it is damaged: its structure does not read, or the bytes
    /// of an entry do not match its CRC-32.
    NotZip,
    /// An entry is compressed.
    Compressed,
    /// An entry is encrypted.
    Encrypted,
    /// An entry is a directory.
    Directory,
    /// Two entries have one name.
    DuplicateName,
    /// An entry is larger than the limit of its name, or an imported file passes a limit of
    /// EXP-7.4.
    TooLarge,
    /// A member of an imported file is a link (EXP-7.4).
    Link,
    /// A member of an imported file is named outside the archive (EXP-7.4).
    Outside,
    /// A member of an imported file is itself an archive (EXP-7.4).
    Nested,
    /// A member of an imported file is of another size than it declares (EXP-7.4).
    SizeDiffers,
}

/// A failure of writing or reading an archive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArchiveError {
    /// The archive is refused, with the name of the entry when one entry is the cause.
    Refused {
        /// Why it is refused.
        refusal: Refusal,
        /// The name of the entry, when one entry is the cause.
        entry: Option<String>,
    },
    /// The file could not be written or read.
    InputOutput,
}

impl ArchiveError {
    /// The refusal `refusal`, caused by no one entry.
    pub(crate) const fn refused(refusal: Refusal) -> Self {
        Self::Refused {
            refusal,
            entry: None,
        }
    }

    /// The refusal `refusal`, caused by the entry `name`.
    pub(crate) fn refused_entry(refusal: Refusal, name: &str) -> Self {
        Self::Refused {
            refusal,
            entry: Some(name.to_owned()),
        }
    }
}
