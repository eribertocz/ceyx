//! How the openings of a session are written (CON-9.11, STO-7.9), and those a read-only server could not
//! write (ADM-6.6): held in memory, so that whoever views a dashboard goes on. Another server does not
//! know them until they are used once the mode ended, which writes them (CON-9.11).

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::error::Failure;
use ceyx_sign_in::session::{
    MOST_OPENINGS, OpeningChange, SessionRecord, StoredOpening, change_opening, keep_opening,
};
use ceyx_storage::sequence::SequenceName;
use ceyx_storage::store::is_read_only;

use super::super::handlers::ServerPorts;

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
/// next one that enters, and so does the one of its session used longest ago once the session has
/// [`MOST_OPENINGS`] here.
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
        held.remove(&key);
        let of_session = || held.iter().filter(|((of, _), _)| of == session);
        if of_session().count() >= MOST_OPENINGS {
            let oldest = of_session()
                .min_by_key(|(_, unwritten)| unwritten.opening.last_used.unix_nanoseconds())
                .map(|(key, _)| key.clone());
            if let Some(oldest) = oldest {
                held.remove(&oldest);
            }
        }
        held.insert(key, Unwritten { opening, is_closed });
    }

    /// Makes `change` in the opening `open` of `session`, and says whether it is one held here.
    pub(super) fn change(
        &self,
        session: &SequenceName,
        open: &str,
        change: &OpeningChange,
    ) -> bool {
        let mut held = self.held();
        if held.is_empty() {
            return false;
        }
        let found = held.get_mut(&(session.clone(), open.to_owned()));
        let is_held = found.is_some();
        if let Some(unwritten) = found {
            change.apply(&mut unwritten.opening);
        }
        is_held
    }

    /// The opening `open` of `session` was written.
    pub(super) fn written(&self, session: &SequenceName, open: &str) {
        let mut held = self.held();
        if !held.is_empty() {
            held.remove(&(session.clone(), open.to_owned()));
        }
    }
}

impl ServerPorts {
    /// Makes `change` in the opening `open` of `session`, on what the session holds when it is written:
    /// what another query or another server changed meanwhile stays. An opening held here, unwritten,
    /// is written with it.
    ///
    /// # Errors
    ///
    /// Those of [`ServerPorts::change`], but that of the read-only mode.
    pub(super) async fn changed_opening(
        &self,
        session: &SequenceName,
        open: &str,
        change: OpeningChange,
    ) -> Result<(), Failure> {
        let now = self.0.clock.wall_time();
        let unwritten = &self.0.viewing.unwritten;
        let is_held = unwritten.change(session, open, &change);
        let in_record = |record: &mut SessionRecord| {
            let Some(held) = unwritten.of(session, open) else {
                return change_opening(&mut record.openings, open, &change);
            };
            match held.into_live() {
                Some(opening) => keep_opening(&mut record.openings, opening, now),
                None => record.openings.retain(|held| held.open != open),
            }
            true
        };
        match self.change(session, &in_record).await {
            Err(failure) if is_read_only(&failure) => {
                let opening = self.opening_of(session, open).await?;
                if let Some(mut opening) = opening.filter(|_| !is_held)
                    && change.apply(&mut opening)
                {
                    unwritten.keep(session, opening, false, now);
                }
                Ok(())
            }
            Err(failure) => Err(failure),
            Ok(()) => {
                unwritten.written(session, open);
                Ok(())
            }
        }
    }

    /// Writes `opening` with `session`, or takes it away when it `is_closed`. A read-only server, which
    /// goes on showing dashboards, holds in memory what it cannot write (ADM-6.6).
    ///
    /// # Errors
    ///
    /// Those of [`ServerPorts::change`], but that of the read-only mode.
    pub(super) async fn kept(
        &self,
        session: &SequenceName,
        opening: StoredOpening,
        is_closed: bool,
    ) -> Result<(), Failure> {
        let now = self.0.clock.wall_time();
        let unwritten = &self.0.viewing.unwritten;
        let change = |record: &mut SessionRecord| {
            if is_closed {
                record.openings.retain(|held| held.open != opening.open);
            } else {
                keep_opening(&mut record.openings, opening.clone(), now);
            }
            true
        };
        match self.change(session, &change).await {
            Err(failure) if is_read_only(&failure) => {
                unwritten.keep(session, opening, is_closed, now);
                Ok(())
            }
            Err(failure) => Err(failure),
            Ok(()) => {
                unwritten.written(session, &opening.open);
                Ok(())
            }
        }
    }
}
