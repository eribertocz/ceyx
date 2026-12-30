//! The work a server holds at once (PRF-6.1): the requests in progress and the open event streams,
//! each up to its maximum; the classes of work it refuses before (PRF-6.5); and whether it holds
//! so much that it is not ready (PRF-6.13).
//!
//! Each piece of work holds a [`HeldPlace`] while it lasts and gives it up when it is dropped, so
//! that nothing is left behind however the work ends. A refusal waits for nothing: it is decided on
//! the counts of this server alone, in memory (PRF-6.4).

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};

use crate::work_class::{RefusalShares, WHOLE, WorkClass};

/// The percentage of a maximum from which a server is crowded (PRF-6.13).
const CROWDED_FROM: u32 = 95;

/// The percentage of each maximum below which a crowded server is no longer so (PRF-6.13).
const NOT_CROWDED_BELOW: u32 = 90;

/// The most work a server holds at once, and what it answers beyond it (PRF-6.1 to PRF-6.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Maximums {
    /// The most requests in progress, `server.requests_in_progress` (PRF-6.2).
    pub requests: u32,
    /// The most open event streams, `server.event_streams` (PRF-6.3).
    pub event_streams: u32,
    /// From which share of the requests each class is refused, `server.shed_thresholds` (PRF-6.5).
    pub shares: RefusalShares,
    /// The wait of a refusal, `server.overload_retry_after` (PRF-6.4).
    pub retry_after: RetryAfterSeconds,
}

/// The maximums of PRF-6.2, PRF-6.3 and PRF-6.5, and the wait of PRF-6.4.
impl Default for Maximums {
    fn default() -> Self {
        Self {
            requests: 2_000,
            event_streams: 10_000,
            shares: RefusalShares::default(),
            retry_after: RetryAfterSeconds::at_least_one(1),
        }
    }
}

/// A kind of work that has a maximum (PRF-6.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A request in progress.
    Request,
    /// An open event stream.
    EventStream,
}

/// What a server holds now.
#[derive(Debug, Default)]
struct Held {
    /// The requests in progress.
    requests: u32,
    /// The open event streams.
    event_streams: u32,
    /// Whether it reached [`CROWDED_FROM`] and has not been below [`NOT_CROWDED_BELOW`] since.
    is_crowded: bool,
}

/// Whether `count` is at least `percent` of `maximum`.
fn reaches(count: u32, maximum: u32, percent: u32) -> bool {
    u64::from(count) * u64::from(WHOLE) >= u64::from(maximum) * u64::from(percent)
}

impl Held {
    /// The count of the work of `kind`.
    const fn count(&mut self, kind: Kind) -> &mut u32 {
        match kind {
            Kind::Request => &mut self.requests,
            Kind::EventStream => &mut self.event_streams,
        }
    }

    /// Looks again at whether the server is crowded, after a count changed.
    fn look(&mut self, maximums: &Maximums) {
        let percent = if self.is_crowded {
            NOT_CROWDED_BELOW
        } else {
            CROWDED_FROM
        };
        self.is_crowded = reaches(self.requests, maximums.requests, percent)
            || reaches(self.event_streams, maximums.event_streams, percent);
    }
}

/// What is told each class refused.
type Refused = Box<dyn Fn(WorkClass) + Send + Sync>;

/// The work a server holds at once, and what it refuses (PRF-6.1 to PRF-6.13).
pub struct ServerLoad {
    /// The most it holds.
    maximums: Maximums,
    /// What it holds.
    held: Mutex<Held>,
    /// What is told each class refused.
    refused: Refused,
}

impl fmt::Debug for ServerLoad {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ServerLoad")
            .field("maximums", &self.maximums)
            .field("held", &self.held)
            .finish_non_exhaustive()
    }
}

impl ServerLoad {
    /// The load of a server that holds nothing yet and at most `maximums`; `refused` is told the
    /// class of each refusal of PRF-6.5, to count it (PRF-6.14).
    ///
    /// ```
    /// use ceyx_limits::{Maximums, ServerLoad};
    ///
    /// let load = ServerLoad::new(Maximums::default(), |_| {});
    /// assert_eq!(load.requests_in_progress(), 0);
    /// ```
    #[must_use]
    pub fn new(maximums: Maximums, refused: impl Fn(WorkClass) + Send + Sync + 'static) -> Self {
        Self {
            maximums,
            held: Mutex::default(),
            refused: Box::new(refused),
        }
    }

    /// What the server holds, also after a thread broke while it counted: each count is changed in
    /// one step, so it is never left half written.
    fn held(&self) -> MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The refusal of work over a maximum or of a class (PRF-6.4).
    fn overloaded(&self) -> Failure {
        Failure::retry_after(
            RetryAfterErrorCode::ADM_OVERLOADED,
            self.maximums.retry_after,
        )
    }

    /// The same refusal of work of `class`, told to who counts them.
    fn refuse(&self, class: Option<WorkClass>) -> Failure {
        if let Some(class) = class {
            (self.refused)(class);
        }
        self.overloaded()
    }

    /// Whether `others` requests in progress leave no room for one more of `class`.
    fn is_refused(&self, others: u32, class: Option<WorkClass>) -> bool {
        let share = class.map_or(WHOLE, |class| self.maximums.shares.of(class));
        reaches(others, self.maximums.requests, share)
    }

    /// Counts one more of `kind`.
    fn hold(self: &Arc<Self>, held: &mut Held, kind: Kind) -> HeldPlace {
        *held.count(kind) += 1;
        held.look(&self.maximums);
        HeldPlace {
            load: Arc::clone(self),
            kind,
        }
    }

    /// Counts one more request in progress, of `class` when it is of one, for as long as the place
    /// it gives lives.
    ///
    /// ```
    /// use std::sync::Arc;
    ///
    /// use ceyx_limits::{Maximums, ServerLoad};
    ///
    /// let maximums = Maximums { requests: 1, ..Maximums::default() };
    /// let load = Arc::new(ServerLoad::new(maximums, |_| {}));
    /// let place = load.start_request(None).unwrap();
    /// let refusal = load.start_request(None).unwrap_err();
    /// assert_eq!(refusal.code_text(), "CYX_ADM_OVERLOADED");
    /// drop(place);
    /// assert!(load.start_request(None).is_ok());
    /// ```
    ///
    /// # Errors
    ///
    /// `CYX_ADM_OVERLOADED` when as many requests as the maximum are in progress, or as many as
    /// the share from which `class` is refused (PRF-6.4, PRF-6.5).
    pub fn start_request(self: &Arc<Self>, class: Option<WorkClass>) -> Result<HeldPlace, Failure> {
        let mut held = self.held();
        if self.is_refused(held.requests, class) {
            drop(held);
            return Err(self.refuse(class));
        }
        Ok(self.hold(&mut held, Kind::Request))
    }

    /// Whether the server takes work of `class` now, asked by a request in progress that holds its
    /// place already and learns the class from what it was sent: the asks of a panel call
    /// (PRF-6.8, PRF-6.11). The request itself is not among those that leave no room.
    ///
    /// ```
    /// use std::sync::Arc;
    ///
    /// use ceyx_limits::{Maximums, ServerLoad, WorkClass};
    ///
    /// let maximums = Maximums { requests: 10, ..Maximums::default() };
    /// let load = Arc::new(ServerLoad::new(maximums, |_| {}));
    /// let places: Vec<_> = (0..9).map(|_| load.start_request(None).unwrap()).collect();
    /// assert!(load.admit(WorkClass::Panels).is_ok());
    /// assert!(load.admit(WorkClass::MemberSearch).is_err());
    /// ```
    ///
    /// # Errors
    ///
    /// `CYX_ADM_OVERLOADED` when as many other requests are in progress as the share from which
    /// `class` is refused (PRF-6.5).
    pub fn admit(&self, class: WorkClass) -> Result<(), Failure> {
        let others = self.requests_in_progress().saturating_sub(1);
        if self.is_refused(others, Some(class)) {
            return Err(self.refuse(Some(class)));
        }
        Ok(())
    }

    /// Counts one more open event stream, for as long as the place it gives lives.
    ///
    /// ```
    /// use std::sync::Arc;
    ///
    /// use ceyx_limits::{Maximums, ServerLoad};
    ///
    /// let maximums = Maximums { event_streams: 1, ..Maximums::default() };
    /// let load = Arc::new(ServerLoad::new(maximums, |_| {}));
    /// let _stream = load.open_event_stream().unwrap();
    /// assert!(load.open_event_stream().is_err());
    /// ```
    ///
    /// # Errors
    ///
    /// `CYX_ADM_OVERLOADED` when as many streams as the maximum are open (PRF-6.3, PRF-6.4).
    pub fn open_event_stream(self: &Arc<Self>) -> Result<HeldPlace, Failure> {
        let mut held = self.held();
        if held.event_streams >= self.maximums.event_streams {
            return Err(self.overloaded());
        }
        Ok(self.hold(&mut held, Kind::EventStream))
    }

    /// Whether the server holds so much that it is not ready: from 95 % of a maximum, and until it
    /// is below 90 % of both (PRF-6.13).
    ///
    /// ```
    /// use std::sync::Arc;
    ///
    /// use ceyx_limits::{Maximums, ServerLoad};
    ///
    /// let maximums = Maximums { requests: 100, ..Maximums::default() };
    /// let load = Arc::new(ServerLoad::new(maximums, |_| {}));
    /// let mut places: Vec<_> = (0..95).map(|_| load.start_request(None).unwrap()).collect();
    /// assert!(load.is_crowded());
    /// places.truncate(90);
    /// assert!(load.is_crowded());
    /// places.truncate(89);
    /// assert!(!load.is_crowded());
    /// ```
    #[must_use]
    pub fn is_crowded(&self) -> bool {
        self.held().is_crowded
    }

    /// The requests in progress that count against the maximum (PRF-6.2).
    ///
    /// ```
    /// use std::sync::Arc;
    ///
    /// use ceyx_limits::{Maximums, ServerLoad};
    ///
    /// let load = Arc::new(ServerLoad::new(Maximums::default(), |_| {}));
    /// let _place = load.start_request(None).unwrap();
    /// assert_eq!(load.requests_in_progress(), 1);
    /// ```
    #[must_use]
    pub fn requests_in_progress(&self) -> u32 {
        self.held().requests
    }

    /// The open event streams (PRF-6.3, PRF-6.14).
    ///
    /// ```
    /// use std::sync::Arc;
    ///
    /// use ceyx_limits::{Maximums, ServerLoad};
    ///
    /// let load = Arc::new(ServerLoad::new(Maximums::default(), |_| {}));
    /// let _place = load.open_event_stream().unwrap();
    /// assert_eq!(load.event_streams_open(), 1);
    /// ```
    #[must_use]
    pub fn event_streams_open(&self) -> u32 {
        self.held().event_streams
    }
}

/// The place of one request in progress or of one open event stream, given up when it is dropped.
#[derive(Debug)]
#[must_use = "the place is given up when it is dropped"]
pub struct HeldPlace {
    /// Where it is counted.
    load: Arc<ServerLoad>,
    /// What it is of.
    kind: Kind,
}

impl Drop for HeldPlace {
    fn drop(&mut self) {
        let mut held = self.load.held();
        let count = held.count(self.kind);
        *count = count.saturating_sub(1);
        held.look(&self.load.maximums);
    }
}
