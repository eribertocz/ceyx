//! A folder of the tree as storage holds it (CON-50.3), and its bucket (CON-49.1).

use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::Date;

use crate::claim::FoldedName;

/// The person whose personal folder it is (CON-16.23).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderOwner {
    /// The issuer, text(2000).
    pub issuer: String,
    /// The subject, text(255).
    pub subject: String,
}

/// The kind of a folder (CON-50.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FolderKind {
    /// `shared`.
    Shared,
    /// `personal`, with its owner and the UTC day it was last used (CON-49.4).
    Personal {
        /// The owner.
        owner: FolderOwner,
        /// `last_used_on`.
        last_used_on: Date,
    },
}

/// A folder of the tree (CON-50.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folder {
    /// Its `id` (CON-17.8).
    pub id: Identifier,
    /// Its name, 1 to 200 code points.
    pub name: String,
    /// Its parent, `None` at the top.
    pub parent: Option<Identifier>,
    /// Its kind.
    pub kind: FolderKind,
}

/// The form of CNV-4.2 of the names of folders, which the caller builds: storage never folds a
/// name itself, and compares only the forms it is given (STO-3.13).
pub trait NameForm: Send + Sync {
    /// The form of CNV-4.2 of `name`.
    fn form(&self, name: &str) -> FoldedName;
}

/// The bucket of the folder `id`: the first byte of the SHA-256 of its UTF-8 bytes (CON-49.1).
#[must_use]
pub fn bucket_of(id: &Identifier) -> u8 {
    ceyx_crypto::sha256(id.as_str().as_bytes())[0]
}
