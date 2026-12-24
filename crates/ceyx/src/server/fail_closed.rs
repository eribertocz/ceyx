//! What must fail closed while a feed cannot be followed (STO-5.17): the sessions held are read again
//! at every request, the folder tree and the grants come from storage, and the technical log names
//! the feed and the step, once for each.

use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};

use ceyx_clock_and_randomness::MonotonicInstant;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_index::library::{FolderView, StoredAccess};
use ceyx_storage::sequence::StepPlace;
use ceyx_storage::session::HeldSessions;
use tokio::sync::{Mutex as AsyncMutex, MutexGuard};

use super::following::behind;
use super::shared::Shared;

/// The folder tree and the grants read from storage, shared by the requests that ask for them
/// together.
#[derive(Default)]
pub(crate) struct AccessOfStorage {
    /// What reads them, one reading at a time.
    reader: AsyncMutex<StoredAccess>,
    /// The start of the last reading and what it gave.
    last: Mutex<Option<(MonotonicInstant, FolderView)>>,
}

impl AccessOfStorage {
    /// Reads the folder tree and the grants for a request that arrived now, unless another
    /// reading started after it did.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when the folder tree is damaged; otherwise the failure of storage.
    async fn read(&self, shared: &Shared) -> Result<(), Failure> {
        let arrived = shared.clock.monotonic();
        let mut reader = self.reader.lock().await;
        let started_after = |started: MonotonicInstant| {
            let after = started.duration_since(arrived);
            after.is_some_and(|after| !after.is_zero())
        };
        if self
            .last()
            .is_some_and(|(started, _)| started_after(started))
        {
            return Ok(());
        }
        let started = shared.clock.monotonic();
        let library = &shared.library;
        let kept = library.index.kept_tree();
        let view = reader.read(shared.store, &library.forms, kept).await?;
        *self.last.lock().unwrap_or_else(PoisonError::into_inner) = Some((started, view));
        Ok(())
    }

    /// The start of the last reading and what it gave.
    fn last(&self) -> Option<(MonotonicInstant, FolderView)> {
        self.last
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// The steps already named in the technical log.
#[derive(Default)]
pub(crate) struct NamedSteps(BTreeSet<(String, u64)>);

impl NamedSteps {
    /// Writes one record for each step of `places` not named yet, in `place` the name of its
    /// object.
    pub(crate) fn log(&mut self, places: &[StepPlace]) {
        for place in places {
            let step = (place.sequence.as_str().to_owned(), place.number.get());
            if self.0.insert(step) {
                tracing::warn!(
                    event = "feed_not_followed",
                    code = ErrorCode::STO_CORRUPT.as_str(),
                    place = object_of(place)
                );
            }
        }
    }
}

/// The name of the object of the step `place`, or of its sequence when it has none, which the form
/// of a step excludes.
pub(super) fn object_of(place: &StepPlace) -> String {
    place.sequence.step_object(place.number).map_or_else(
        |_| place.sequence.as_str().to_owned(),
        |object| object.as_str().to_owned(),
    )
}

impl Shared {
    /// The steps at which a feed cannot be followed now (STO-5.17).
    pub(super) fn not_followed(&self) -> Vec<StepPlace> {
        self.library.following.not_followed(self.clock.monotonic())
    }

    /// The sessions held in memory, to look for the session of a request: each is read again at
    /// every request while a feed cannot be followed, and served from memory otherwise (STO-5.17,
    /// STO-7.7).
    pub(super) async fn held_sessions(&self) -> MutexGuard<'_, HeldSessions> {
        let mut sessions = self.memory.lock().await;
        sessions.read_every_time(!self.not_followed().is_empty());
        sessions
    }

    /// Reads from storage the folder tree and the grants a request is decided with, while a feed
    /// cannot be followed (STO-5.17). It is asked once the session is found valid.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when the folder tree is damaged; otherwise the failure of storage.
    pub(super) async fn read_access(&self) -> Result<(), Failure> {
        if self.not_followed().is_empty() {
            return Ok(());
        }
        self.library.access.read(self).await
    }

    /// The folder tree and the grants of storage while a feed cannot be followed, `None` while the
    /// index is trusted (STO-5.17).
    ///
    /// # Errors
    ///
    /// `CYX_STO_INDEX_BEHIND` when they were not read since that feed cannot be followed: what was
    /// read for an earlier one decides nothing, and the person asks again.
    pub(super) fn stored_access(&self) -> Result<Option<FolderView>, Failure> {
        if self.not_followed().is_empty() {
            return Ok(None);
        }
        let following = &self.library.following;
        let read = self.library.access.last();
        let read = read.filter(|(started, _)| !following.not_followed(*started).is_empty());
        read.map(|(_, view)| Some(view)).ok_or_else(behind)
    }
}
