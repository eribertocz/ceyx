//! The name of a claim sequence, `names/<name>` (STO-2.3, CON-52.1).

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;

use crate::removal::hexadecimal_text;
use crate::sequence::SequenceName;

/// The prefix of the claim sequences (STO-2.3).
const NAMES_PREFIX: &str = "names/";

/// The kind of an item that claims a name in a folder (CON-52.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimKind {
    /// `dashboard`.
    Dashboard,
    /// `pattern`.
    Pattern,
    /// `library_panel`.
    LibraryPanel,
}

impl ClaimKind {
    /// The kind as CON-52.1 writes it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dashboard => "dashboard",
            Self::Pattern => "pattern",
            Self::LibraryPanel => "library_panel",
        }
    }
}

/// A name in the form of CNV-4.2: in NFC, then mapped by simple case folding, with its
/// diacritics kept (CON-52.1). The caller builds the form; storage never folds or compares text
/// itself.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FoldedName(String);

impl FoldedName {
    /// The name `folded`, already in the form of CNV-4.2, or `None` when it is empty.
    #[must_use]
    pub fn new(folded: &str) -> Option<Self> {
        (!folded.is_empty()).then(|| Self(folded.to_owned()))
    }

    /// The text of the form.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The claim of a name of a kind in a folder: the sequence `names/<name>` (STO-3.12, CON-52.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimName(SequenceName);

impl ClaimName {
    /// The claim of `name`, of an item of `kind`, in the folder `folder`: `names/` and the 64
    /// lowercase hexadecimal digits of the SHA-256 of the folder's `id`, one line feed, the
    /// kind, one line feed and the name, in UTF-8 (CON-52.1).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the name is not a sequence name, which its form excludes.
    pub fn new(folder: &Identifier, kind: ClaimKind, name: &FoldedName) -> Result<Self, Failure> {
        let bytes = format!("{}\n{}\n{}", folder.as_str(), kind.as_str(), name.as_str());
        let digest = ceyx_crypto::sha256(bytes.as_bytes());
        SequenceName::new(&format!("{NAMES_PREFIX}{}", hexadecimal_text(&digest))).map(Self)
    }

    /// The claim sequence.
    #[must_use]
    pub const fn sequence(&self) -> &SequenceName {
        &self.0
    }
}
