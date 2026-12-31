//! The openings a read-only server could not write (ADM-6.6): held in memory, so that whoever views a
//! dashboard goes on. Another server does not know them until they are used once the mode ended, which
//! writes them (CON-9.11).

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use ceyx_clock_and_randomness::WallTime;
use ceyx_sign_in::session::StoredOpening;
use ceyx_storage::sequence::SequenceName;

/// An opening not written.
#[derive(Clone, Debug)]
pub(super) struct Unwritten {
    /// The opening.
    opening: StoredOpening,
    /// Whether it was closed: storage may still hold it.
    is_closed: bool,
}

impl Unwritten {
    /// The opening, unless it was closed.
    pub(super) fn into_live(self) -> Option<StoredOpening> {
        (!self.is_closed).then_some(self.opening)
    }
}

/// The openings not written, by their session and their `open`. Those that ended by time leave at the
/// next one that enters.
#[derive(Default)]
pub(super) struct UnwrittenOpenings(Mutex<BTreeMap<(SequenceName, String), Unwritten>>);

impl UnwrittenOpenings {
    /// What is held: each change of it is whole.
    fn held(&self) -> MutexGuard<'_, BTreeMap<(SequenceName, String), Unwritten>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The opening `open` of `session`, when it is one.
    pub(super) fn of(&self, session: &SequenceName, open: &str) -> Option<Unwritten> {
        let held = self.held();
        if held.is_empty() {
            return None;
        }
        held.get(&(session.clone(), open.to_owned())).cloned()
    }

    /// Holds `opening` of `session` at `now`, closed when it `is_closed`.
    pub(super) fn keep(
        &self,
        session: &SequenceName,
        opening: StoredOpening,
        is_closed: bool,
        now: WallTime,
    ) {
        let mut held = self.held();
        held.retain(|_, unwritten| !unwritten.opening.has_ended(now));
        let key = (session.clone(), opening.open.clone());
        held.insert(key, Unwritten { opening, is_closed });
    }

    /// The opening `open` of `session` was written.
    pub(super) fn written(&self, session: &SequenceName, open: &str) {
        let mut held = self.held();
        if !held.is_empty() {
            held.remove(&(session.clone(), open.to_owned()));
        }
    }
}
