//! The documents kept until their `keep_until` (CON-12.3): one per role and contract major,
//! so that a document asked again within its time has the same identity (CON-29.6).

use std::sync::{Mutex, PoisonError};

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::DocumentIdentity;
use ceyx_contracts::error::Failure;
use ceyx_http_server::ContractMajor;
use ceyx_roles::Role;

/// A document in canonical form, its identity and until when it may be kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct HeldDocument {
    /// The canonical bytes.
    pub(super) bytes: Vec<u8>,
    /// The identity of the bytes (CON-1.5).
    pub(super) identity: DocumentIdentity,
    /// Its `keep_until`.
    pub(super) keep_until: WallTime,
}

/// A held document, with the role and the major it was made for.
#[derive(Debug)]
struct HeldEntry {
    /// The role.
    role: Role,
    /// The major.
    major: ContractMajor,
    /// The document.
    document: HeldDocument,
}

/// The documents held by one handler.
#[derive(Debug, Default)]
pub(super) struct HeldDocuments {
    /// The entries, at most one per role and major.
    entries: Mutex<Vec<HeldEntry>>,
}

impl HeldDocuments {
    /// The document of `role` in `major` held at `now`, the one `make` gives when none is held
    /// or its `keep_until` is not after `now`.
    ///
    /// # Errors
    ///
    /// The failure of `make`, unchanged.
    pub(super) fn current(
        &self,
        role: Role,
        major: ContractMajor,
        now: WallTime,
        make: impl FnOnce() -> Result<HeldDocument, Failure>,
    ) -> Result<HeldDocument, Failure> {
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        let position = entries
            .iter()
            .position(|entry| entry.role == role && entry.major == major);
        if let Some(entry) = position.and_then(|position| entries.get(position))
            && now < entry.document.keep_until
        {
            return Ok(entry.document.clone());
        }
        let document = make()?;
        let entry = HeldEntry {
            role,
            major,
            document: document.clone(),
        };
        match position.and_then(|position| entries.get_mut(position)) {
            Some(held) => *held = entry,
            None => entries.push(entry),
        }
        Ok(document)
    }
}
