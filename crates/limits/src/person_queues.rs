//! The queues of queries of a server, one per person (PRF-6.15, PRF-6.17, ADM-5.5). They only say
//! when a query may leave: who asks sends it to Accipiter.
//!
//! A query joins the queue of its person ([`PersonQueues::join`]), waits for its turn
//! ([`WaitingQuery::turn`]) and holds its place in Accipiter until it is dropped ([`SentQuery`]).
//! Dropping it at any moment, as a cancelled ask does, gives its place up at once. A query leaves
//! only once those before it left, so each one that joined is waited for or dropped.

use std::collections::BTreeMap;
use std::fmt;
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant};
use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use tokio::sync::Notify;

use crate::person_queue::{PersonQueue, QueryLimits, Room};
use crate::requests::{PersonKey, wait_of};

/// The most queries of a person that wait on a server (CON-9.13).
const MOST_WAITING: usize = 500;

/// How many servers are alive at an instant (STO-7.5).
type ServersAliveAt = Box<dyn Fn(MonotonicInstant) -> NonZeroU32 + Send + Sync>;

/// What every query of a server shares.
struct Server {
    /// The clock port.
    clock: Arc<dyn Clock>,
    /// The servers alive.
    servers_alive: ServersAliveAt,
}

/// What is told, for each query that joins, how many wait then in the queue of its person.
type Joined = Box<dyn Fn(usize) + Send + Sync>;

/// The queue of each person who asked lately. A query holds a copy of its own.
type People = BTreeMap<PersonKey, Arc<Mutex<PersonQueue>>>;

/// What `mutex` holds, also after a thread broke while it held it: a queue is changed in whole
/// steps.
fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The queues of queries of a server, one per person (PRF-6.15).
pub struct PersonQueues {
    /// What every query shares.
    server: Arc<Server>,
    /// The queues.
    people: Mutex<People>,
    /// What is told how many wait when a query joins.
    joined: Joined,
}

/// It shows no person.
impl fmt::Debug for PersonQueues {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("PersonQueues")
    }
}

impl PersonQueues {
    /// The queues of a server on `clock`, with no query, which takes the share of each limit that
    /// the servers `servers_alive` counts give it (PRF-6.17). For each query that joins, `joined` is
    /// told how many of its person wait then, that one included, and 0 when it leaves at once
    /// (PRF-6.14).
    ///
    /// ```
    /// use std::num::NonZeroU32;
    /// use std::sync::Arc;
    ///
    /// use ceyx_clock_and_randomness::{ManualClock, WallTime};
    /// use ceyx_limits::PersonQueues;
    ///
    /// let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)));
    /// let queues = PersonQueues::new(clock, |_| NonZeroU32::MIN, |_| {});
    /// assert_eq!(queues.people(), 0);
    /// ```
    #[must_use]
    pub fn new(
        clock: Arc<dyn Clock>,
        servers_alive: impl Fn(MonotonicInstant) -> NonZeroU32 + Send + Sync + 'static,
        joined: impl Fn(usize) + Send + Sync + 'static,
    ) -> Self {
        Self {
            server: Arc::new(Server {
                clock,
                servers_alive: Box::new(servers_alive),
            }),
            people: Mutex::default(),
            joined: Box::new(joined),
        }
    }

    /// Puts one more query of `person` at the end of their queue, whose limits are now `limits`:
    /// the queries leave in the order in which they join. One that nothing holds back has its turn at
    /// once.
    ///
    /// ```
    /// use std::num::NonZeroU32;
    /// use std::sync::Arc;
    ///
    /// use ceyx_clock_and_randomness::{ManualClock, WallTime};
    /// use ceyx_limits::{PersonKey, PersonQueues, QueryLimits};
    ///
    /// let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)));
    /// let queues = PersonQueues::new(clock, |_| NonZeroU32::MIN, |_| {});
    /// let ana = PersonKey::new("https://id.example.com", "ana");
    /// let limits = QueryLimits {
    ///     requests_at_once: NonZeroU32::new(8).unwrap(),
    ///     requests_per_minute: NonZeroU32::new(120).unwrap(),
    /// };
    /// let _query = queues.join(&ana, limits).unwrap();
    /// assert_eq!(queues.people(), 1);
    /// ```
    ///
    /// # Errors
    ///
    /// `CYX_VIEW_QUEUE_FULL` when 500 queries of `person` wait (CON-9.13); its wait is the whole
    /// seconds, rounded up, until the first of them may leave, at least 1 and at most 60.
    pub fn join(&self, person: &PersonKey, limits: QueryLimits) -> Result<WaitingQuery, Failure> {
        let shared = Arc::clone(
            locked(&self.people)
                .entry(person.clone())
                .or_insert_with(|| Arc::new(Mutex::new(PersonQueue::new(limits)))),
        );
        let now = self.server.clock.monotonic();
        let servers_alive = (self.server.servers_alive)(now);
        let mut queue = locked(&shared);
        queue.limits = limits;
        if queue.length() >= MOST_WAITING {
            let wait = match queue.room(now, servers_alive) {
                Room::After(wait) => wait,
                Room::Now | Room::WhenOneEnds => Duration::ZERO,
            };
            return Err(Failure::retry_after(
                RetryAfterErrorCode::VIEW_QUEUE_FULL,
                wait_of(wait),
            ));
        }
        let (number, wakes) = queue.join(now, servers_alive);
        let waiting = wakes.as_ref().map_or(0, |_| queue.length());
        drop(queue);
        (self.joined)(waiting);
        let place = Place {
            server: Arc::clone(&self.server),
            queue: shared,
            number,
            is_sent: wakes.is_none(),
        };
        let wakes = wakes.unwrap_or_default();
        Ok(WaitingQuery { place, wakes })
    }

    /// Forgets the people of whom no query waits or is in Accipiter and none left in the last 60
    /// seconds, so that memory holds only those who ask.
    ///
    /// ```
    /// use std::num::NonZeroU32;
    /// use std::sync::Arc;
    /// use std::time::Duration;
    ///
    /// use ceyx_clock_and_randomness::{ManualClock, WallTime};
    /// use ceyx_limits::{PersonKey, PersonQueues, QueryLimits};
    ///
    /// let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)));
    /// let queues = PersonQueues::new(Arc::clone(&clock) as _, |_| NonZeroU32::MIN, |_| {});
    /// let ana = PersonKey::new("https://id.example.com", "ana");
    /// let limits = QueryLimits {
    ///     requests_at_once: NonZeroU32::new(8).unwrap(),
    ///     requests_per_minute: NonZeroU32::new(120).unwrap(),
    /// };
    /// drop(queues.join(&ana, limits).unwrap());
    /// queues.forget_idle();
    /// assert_eq!(queues.people(), 1);
    /// clock.advance(Duration::from_secs(60));
    /// queues.forget_idle();
    /// assert_eq!(queues.people(), 0);
    /// ```
    pub fn forget_idle(&self) {
        let now = self.server.clock.monotonic();
        locked(&self.people).retain(|_, queue| {
            let has_queries = Arc::strong_count(queue) > 1;
            has_queries || !locked(queue).is_forgotten(now)
        });
    }

    /// How many people have a queue.
    ///
    /// ```
    /// use std::num::NonZeroU32;
    /// use std::sync::Arc;
    ///
    /// use ceyx_clock_and_randomness::{ManualClock, WallTime};
    /// use ceyx_limits::PersonQueues;
    ///
    /// let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)));
    /// let queues = PersonQueues::new(clock, |_| NonZeroU32::MIN, |_| {});
    /// assert_eq!(queues.people(), 0);
    /// ```
    #[must_use]
    pub fn people(&self) -> usize {
        locked(&self.people).len()
    }

    /// How many queries of `person` wait.
    #[cfg(test)]
    pub(crate) fn waiting(&self, person: &PersonKey) -> usize {
        let people = locked(&self.people);
        people.get(person).map_or(0, |queue| locked(queue).length())
    }
}

/// The place of a query in the queue of its person, given up when it is dropped.
struct Place {
    /// What every query shares.
    server: Arc<Server>,
    /// The queue of its person.
    queue: Arc<Mutex<PersonQueue>>,
    /// Its number in the queue.
    number: u64,
    /// Whether it left for Accipiter.
    is_sent: bool,
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut queue = locked(&self.queue);
        if self.is_sent {
            queue.end();
        } else {
            queue.cancel(self.number);
        }
    }
}

impl Place {
    /// Leaves for Accipiter if its turn came; otherwise, gives how long until it may have come, or
    /// `None` when another query wakes it.
    fn try_to_leave(&mut self) -> Result<(), Option<Duration>> {
        if self.is_sent {
            return Ok(());
        }
        let now = self.server.clock.monotonic();
        let servers_alive = (self.server.servers_alive)(now);
        let mut queue = locked(&self.queue);
        if !queue.is_first(self.number) {
            return Err(None);
        }
        match queue.room(now, servers_alive) {
            Room::Now => {
                queue.leave(self.number, now);
                self.is_sent = true;
                Ok(())
            }
            Room::After(wait) => Err(Some(wait)),
            Room::WhenOneEnds => Err(None),
        }
    }
}

/// A query that joined the queue of its person and waits for its turn, which may have come already.
/// Dropped, it leaves the queue at once.
#[must_use = "a query leaves the queue when it is dropped"]
pub struct WaitingQuery {
    /// Its place.
    place: Place,
    /// What wakes it.
    wakes: Arc<Notify>,
}

/// It shows no person.
impl fmt::Debug for WaitingQuery {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("WaitingQuery")
    }
}

impl WaitingQuery {
    /// Waits until the query may leave for Accipiter: those before it left, one less than the most
    /// requests at once are there, and the last 60 seconds have room (PRF-6.15, PRF-6.17). The
    /// query is to be sent at once.
    ///
    /// ```
    /// use std::num::NonZeroU32;
    /// use std::sync::Arc;
    ///
    /// use ceyx_clock_and_randomness::{ManualClock, WallTime};
    /// use ceyx_limits::{PersonKey, PersonQueues, QueryLimits};
    ///
    /// let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)));
    /// let queues = PersonQueues::new(clock, |_| NonZeroU32::MIN, |_| {});
    /// let ana = PersonKey::new("https://id.example.com", "ana");
    /// let limits = QueryLimits {
    ///     requests_at_once: NonZeroU32::new(8).unwrap(),
    ///     requests_per_minute: NonZeroU32::new(120).unwrap(),
    /// };
    /// let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
    /// let sent = runtime.block_on(queues.join(&ana, limits).unwrap().turn());
    /// assert_eq!(format!("{sent:?}"), "SentQuery");
    /// ```
    pub async fn turn(self) -> SentQuery {
        let Self { mut place, wakes } = self;
        loop {
            match place.try_to_leave() {
                Ok(()) => return SentQuery { place },
                Err(None) => wakes.notified().await,
                Err(Some(wait)) => {
                    tokio::select! {
                        () = wakes.notified() => {}
                        () = place.server.clock.sleep(wait) => {}
                    }
                }
            }
        }
    }
}

/// A query in Accipiter: it holds its place there until it is dropped, once it is answered or
/// cancelled.
#[must_use = "the place of the query in Accipiter is given up when it is dropped"]
pub struct SentQuery {
    /// Its place.
    place: Place,
}

/// It shows no person.
impl fmt::Debug for SentQuery {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SentQuery")
    }
}

impl SentQuery {
    /// Puts the query back at the head of its queue, for Accipiter rejected it for a limit
    /// (`ACC_LIM_CONCURRENCY`, `ACC_LIM_RATE`) and asked to wait `wait`: no query of the person
    /// leaves before, since Accipiter would reject it too (PRF-6.15).
    ///
    /// ```
    /// use std::num::NonZeroU32;
    /// use std::sync::Arc;
    ///
    /// use ceyx_clock_and_randomness::{ManualClock, WallTime};
    /// use ceyx_contracts::error::RetryAfterSeconds;
    /// use ceyx_limits::{PersonKey, PersonQueues, QueryLimits};
    ///
    /// let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)));
    /// let queues = PersonQueues::new(clock, |_| NonZeroU32::MIN, |_| {});
    /// let ana = PersonKey::new("https://id.example.com", "ana");
    /// let limits = QueryLimits {
    ///     requests_at_once: NonZeroU32::new(8).unwrap(),
    ///     requests_per_minute: NonZeroU32::new(120).unwrap(),
    /// };
    /// let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
    /// let sent = runtime.block_on(queues.join(&ana, limits).unwrap().turn());
    /// let again = sent.rejected(RetryAfterSeconds::at_least_one(2));
    /// assert_eq!(format!("{again:?}"), "WaitingQuery");
    /// ```
    pub fn rejected(self, wait: RetryAfterSeconds) -> WaitingQuery {
        let Self { mut place } = self;
        let wait = Duration::from_secs(u64::from(wait.get()));
        let now = place.server.clock.monotonic();
        let wakes = locked(&place.queue).reject(place.number, now, wait);
        place.is_sent = false;
        WaitingQuery { place, wakes }
    }
}
