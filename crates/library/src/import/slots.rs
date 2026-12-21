//! How many imports run at once: at most 1 per person and the configured number per server
//! (EXP-7.5, CFG-7.10). Counted in the memory of the server.

use std::collections::BTreeSet;
use std::sync::Mutex;

use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_roles::Person;

/// The imports running on this server, by person (EXP-7.5).
#[derive(Debug)]
pub struct ImportSlots {
    /// The most imports at once on this server, `limits.imports_at_once`.
    most: usize,
    /// The people whose import runs.
    running: Mutex<BTreeSet<(String, String)>>,
}

/// An import that holds its slot; the slot is given back when it is dropped.
#[derive(Debug)]
pub struct ImportSlot<'a> {
    /// The slots it was taken from.
    slots: &'a ImportSlots,
    /// The person.
    person: (String, String),
}

impl ImportSlots {
    /// The slots of a server that runs at most `most` imports at once (CFG-7.10).
    #[must_use]
    pub fn new(most: usize) -> Self {
        Self {
            most,
            running: Mutex::new(BTreeSet::new()),
        }
    }

    /// Takes a slot for an import of `person`.
    ///
    /// # Errors
    ///
    /// `CYX_EXP_IMPORT_BUSY` when an import of the person runs, or the imports of the server
    /// are all running (EXP-7.5); [`Failure::internal`] when the lock is broken.
    pub fn take(&self, person: &Person) -> Result<ImportSlot<'_>, Failure> {
        let key = (person.issuer.clone(), person.subject.clone());
        let mut running = self.running.lock().map_err(|_| Failure::internal())?;
        if running.contains(&key) || running.len() >= self.most {
            return Err(busy());
        }
        running.insert(key.clone());
        Ok(ImportSlot {
            slots: self,
            person: key,
        })
    }
}

/// `CYX_EXP_IMPORT_BUSY`, with the shortest wait: the slot frees when another import ends.
const fn busy() -> Failure {
    Failure::retry_after(
        RetryAfterErrorCode::EXP_IMPORT_BUSY,
        RetryAfterSeconds::at_least_one(1),
    )
}

impl Drop for ImportSlot<'_> {
    fn drop(&mut self) {
        if let Ok(mut running) = self.slots.running.lock() {
            running.remove(&self.person);
        }
    }
}
