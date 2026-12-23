//! Backup and restore of a store (STO-11.4, STO-11.9, STO-11.10, STO-11.16 to STO-11.18): the
//! work of `ceyx backup` and `ceyx restore`, without their commands.
//!
//! [`backup_store`] makes a consistent cut of a store (STO-11.9) and writes it as one archive
//! (STO-11.16, through the door `archive`) beside its path, verifies it as a restore does and
//! renames it to the path (STO-11.17); the archive of a folder is the one [`archive_in`] names
//! (REL-4.3). [`verify_archive`] reads an archive whole and verifies
//! it before anything is written (STO-11.10, STO-11.18); [`verify_backup`] also tells whether any
//! byte of the file changed (REL-4.4); [`restore_archive`] writes a verified
//! archive into an empty store. Neither registers a feed identity, and backup writes nothing to
//! the store.
//!
//! What is kept (STO-11.16): every step of every sequence but `registry`, the sequences under
//! `feeds/` and, from 0.3.0, `work/`, and, from 0.2.0, the sealed sequences under `sessions/`, `sign_in_attempts/` and
//! `renewal_claims/` (STO-7.6), and the content objects those steps name; nothing under
//! `proof/`. An archive holds no sealed step, and a restore refuses one.
//!
//! Nothing here logs a step, a body or a content.

use ceyx_contracts::error::{ErrorCode, Failure};

pub use file::{archive_in, backup_store};
pub use restore::restore_archive;
pub use verify::{VerifiedArchive, verify_archive, verify_backup};

mod cut;
mod file;
mod names;
mod objects;
mod restore;
mod same_bytes;
mod verify;

/// A failure of a backup or a restore, with the name of the object or the entry it concerns
/// when there is one (ADM-7.9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArchiveFailure {
    /// The failure.
    pub failure: Failure,
    /// The name of the object or of the entry of the archive, when one is the cause.
    pub object: Option<String>,
}

impl ArchiveFailure {
    /// `failure`, concerning no one object.
    const fn unnamed(failure: Failure) -> Self {
        Self {
            failure,
            object: None,
        }
    }

    /// `failure`, concerning the object or entry `object`.
    fn named(failure: Failure, object: &str) -> Self {
        Self {
            failure,
            object: Some(object.to_owned()),
        }
    }

    /// `CYX_STO_ARCHIVE_INVALID` (STO-11.10), concerning the entry `entry` when given.
    fn invalid(entry: Option<&str>) -> Self {
        Self {
            failure: Failure::new(ErrorCode::STO_ARCHIVE_INVALID),
            object: entry.map(str::to_owned),
        }
    }
}

/// The objects an archive holds, by kind: what a restore writes (ADM-7.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArchiveCounts {
    /// The content objects.
    pub contents: usize,
    /// The steps of the sequences.
    pub steps: usize,
}

#[cfg(test)]
mod tests;
