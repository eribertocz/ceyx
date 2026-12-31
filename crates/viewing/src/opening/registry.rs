//! The calls in course of a server, and what the calls of one opening share.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ceyx_accipiter_client::SessionTicket;
use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::frames::MOST_OPEN_STREAMS;
use ceyx_roles::Person;
use ceyx_storage::sequence::SequenceName;
use tokio::sync::Semaphore;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use super::session::NotCurrent;
use crate::port::{CallName, Reader};

/// The most calls in progress of an opening (CON-9.16).
const MOST_CALLS: usize = 4;

/// How long a person over their calls at once waits before the next try (ADM-5.2).
const NEXT_TRY_SECONDS: u32 = 1;

/// What a call in course is told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Control {
    /// Its ask of this name is cancelled (CON-9.5).
    Cancel(String),
    /// Its opening was closed or its session ended: it ends at once (CON-14.6).
    Stop,
}

/// What the calls in course of an opening share on this server.
#[derive(Debug)]
pub(crate) struct LiveOpening {
    /// The places of the streams open at once (PRF-3.15).
    pub(crate) streams: Arc<Semaphore>,
    /// Held by the one query that opens its session of Accipiter again: the ticket whose session could
    /// not be opened again, and why.
    pub(crate) reopening: tokio::sync::Mutex<Option<(SessionTicket, NotCurrent)>>,
}

/// An opening, known by its session and its identifier.
type OpeningKey = (SequenceName, String);

/// A call in course.
struct HeldCall {
    /// Its opening.
    opening: OpeningKey,
    /// Its name.
    name: CallName,
    /// Whose it is.
    person: Person,
    /// What tells it.
    control: UnboundedSender<Control>,
}

/// What is held.
#[derive(Default)]
struct Held {
    /// What each opening with a call in course shares.
    openings: BTreeMap<OpeningKey, Arc<LiveOpening>>,
    /// The calls in course, by their number.
    calls: BTreeMap<u64, HeldCall>,
    /// The number of the next call.
    next: u64,
}

/// The calls in course of a server.
#[derive(Default)]
pub(crate) struct Registry(Mutex<Held>);

/// A call that entered.
pub(crate) struct EnteredCall {
    /// Its place, given up when it is dropped.
    pub(crate) place: CallPlace,
    /// What it is told.
    pub(crate) control: UnboundedReceiver<Control>,
    /// What it shares with the others of its opening.
    pub(crate) opening: Arc<LiveOpening>,
}

impl Registry {
    /// What is held: each change of it is whole.
    fn held(&self) -> MutexGuard<'_, Held> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Enters the call `name` of the opening `open` of `reader`, who may have `most` in course on this
    /// server, whatever the opening and the session (ADM-5.1, ADM-5.3).
    ///
    /// # Errors
    ///
    /// `CYX_ADM_TOO_MANY_REQUESTS` over `most`; `CYX_VIEW_TOO_MANY_ASKS` when 4 calls of the opening are
    /// in progress (CON-9.16).
    pub(crate) fn enter(
        self: &Arc<Self>,
        reader: &Reader,
        open: &str,
        name: CallName,
        most: usize,
    ) -> Result<EnteredCall, Failure> {
        let mut held = self.held();
        let of_person = held.calls.values();
        let of_person = of_person.filter(|call| call.person == reader.person);
        if of_person.count() >= most {
            return Err(Failure::retry_after(
                RetryAfterErrorCode::ADM_TOO_MANY_REQUESTS,
                RetryAfterSeconds::at_least_one(NEXT_TRY_SECONDS),
            ));
        }
        let key = (reader.session.clone(), open.to_owned());
        let in_progress = held.calls.values().filter(|call| call.opening == key);
        if in_progress.count() >= MOST_CALLS {
            return Err(Failure::new(ErrorCode::VIEW_TOO_MANY_ASKS));
        }
        let shared = held.openings.entry(key.clone()).or_insert_with(|| {
            Arc::new(LiveOpening {
                streams: Arc::new(Semaphore::new(MOST_OPEN_STREAMS)),
                reopening: tokio::sync::Mutex::default(),
            })
        });
        let shared = Arc::clone(shared);
        let number = held.next;
        held.next += 1;
        let (sender, control) = unbounded_channel();
        let call = HeldCall {
            opening: key,
            name,
            person: reader.person.clone(),
            control: sender,
        };
        held.calls.insert(number, call);
        let place = CallPlace {
            registry: Arc::clone(self),
            number,
        };
        Ok(EnteredCall {
            place,
            control,
            opening: shared,
        })
    }

    /// Tells `control` to the calls `is_told` picks, by their opening and their name.
    fn tell(&self, control: &Control, is_told: impl Fn(&OpeningKey, &CallName) -> bool) {
        for call in self.held().calls.values() {
            if is_told(&call.opening, &call.name) {
                // A call that just ended has nobody to tell.
                let _ended = call.control.send(control.clone());
            }
        }
    }

    /// Cancels the ask `ask` of the call `name` of the opening `open` of `session`; nothing when it is
    /// not carried here (CON-9.5).
    pub(crate) fn cancel(&self, session: &SequenceName, open: &str, name: &CallName, ask: &str) {
        self.tell(&Control::Cancel(ask.to_owned()), |opening, call| {
            opening.0 == *session && opening.1 == open && call == name
        });
    }

    /// Ends the calls of the opening `open` of `session`.
    pub(crate) fn stop_opening(&self, session: &SequenceName, open: &str) {
        let is_told =
            |opening: &OpeningKey, _: &CallName| opening.0 == *session && opening.1 == open;
        self.tell(&Control::Stop, is_told);
    }

    /// Ends the calls of `session`.
    pub(crate) fn stop_session(&self, session: &SequenceName) {
        self.tell(&Control::Stop, |opening, _| opening.0 == *session);
    }

    /// The sessions that have a call in course.
    pub(crate) fn sessions(&self) -> BTreeSet<SequenceName> {
        let held = self.held();
        let calls = held.calls.values();
        calls.map(|call| call.opening.0.clone()).collect()
    }

    /// The openings something is held of.
    #[cfg(test)]
    pub(crate) fn openings(&self) -> usize {
        self.held().openings.len()
    }
}

/// The place of a call in course. Dropped, nothing of the call is held any more, and nothing of its
/// opening once no other call uses it.
pub(crate) struct CallPlace {
    /// Where it is held.
    registry: Arc<Registry>,
    /// Its number.
    number: u64,
}

impl Drop for CallPlace {
    fn drop(&mut self) {
        let mut held = self.registry.held();
        let Some(ended) = held.calls.remove(&self.number) else {
            return;
        };
        if held
            .calls
            .values()
            .all(|call| call.opening != ended.opening)
        {
            held.openings.remove(&ended.opening);
        }
    }
}
