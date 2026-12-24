//! A folder of the tree as storage holds it (CON-50.3), and its bucket (CON-49.1).

use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::{Date, Instant};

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

/// Where a folder is in the trash bin (CON-50.3, CON-66.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderTrash {
    /// When it was sent there.
    pub since: Instant,
    /// When it is removed (CON-66.4).
    pub until: Instant,
    /// Its parent before, absent when it was at the top.
    pub from: Option<Identifier>,
    /// The folder whose deletion sent it there, absent for that folder itself.
    pub with: Option<Identifier>,
    /// Who deleted it, stored only (ROL-9.5).
    pub by: FolderOwner,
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
    /// Where it is in the trash bin, `None` out of it. A folder in the trash bin is at the top
    /// and takes part in no comparison of names (CON-66.3).
    pub trash: Option<FolderTrash>,
}

impl Folder {
    /// Whether the folder is in the trash bin.
    #[must_use]
    pub const fn in_trash(&self) -> bool {
        self.trash.is_some()
    }

    /// The bytes the folder takes in memory, its texts included (STO-12.22).
    #[must_use]
    pub fn memory_bytes(&self) -> usize {
        let id = |id: &Option<Identifier>| id.as_ref().map_or(0, |id| id.as_str().len());
        let of = |owner: &FolderOwner| owner.issuer.capacity() + owner.subject.capacity();
        let kind = match &self.kind {
            FolderKind::Shared => 0,
            FolderKind::Personal {
                owner,
                last_used_on,
            } => of(owner) + last_used_on.as_str().len(),
        };
        let trash = self.trash.as_ref().map_or(0, |trash| {
            id(&trash.from)
                + id(&trash.with)
                + trash.since.as_str().len()
                + trash.until.as_str().len()
                + of(&trash.by)
        });
        size_of::<Self>()
            + self.id.as_str().len()
            + self.name.capacity()
            + id(&self.parent)
            + kind
            + trash
    }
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
