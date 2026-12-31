//! The queue of the queries of one person (PRF-6.15, PRF-6.17): which may leave for Accipiter now,
//! and which wait and for how long.

use std::collections::{BTreeMap, VecDeque};
use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::MonotonicInstant;
use tokio::sync::Notify;

use crate::requests::{WINDOW, forget_old};
use crate::share::share_of;

/// What Accipiter allows a person (`accipiter.capabilities`, PRF-6.15).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QueryLimits {
    /// Their most requests at once, `concurrent_requests`.
    pub requests_at_once: NonZeroU32,
    /// Their most requests in a sliding 60 seconds, `requests_per_minute`.
    pub requests_per_minute: NonZeroU32,
}

impl QueryLimits {
    /// The queries of the person this server may have in Accipiter at once when `servers_alive`
    /// are alive: one under the limit, divided and rounded down, never below 1 (PRF-6.15,
    /// PRF-6.17).
    fn at_once(self, servers_alive: NonZeroU32) -> usize {
        let share = (self.requests_at_once.get() - 1) / servers_alive;
        usize::try_from(share.max(1)).unwrap_or(usize::MAX)
    }

    /// Those it may send in a sliding 60 seconds, divided as ADM-5.3 says (PRF-6.17).
    fn per_minute(self, servers_alive: NonZeroU32) -> usize {
        let share = share_of(self.requests_per_minute.get(), servers_alive);
        usize::try_from(share).unwrap_or(usize::MAX)
    }
}

/// Whether the first query that waits may leave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Room {
    /// It may leave now.
    Now,
    /// It may leave after this time at the soonest.
    After(Duration),
    /// It may leave when one that is in Accipiter ends.
    WhenOneEnds,
}

/// The queue of one person.
#[derive(Debug)]
pub(crate) struct PersonQueue {
    /// The last limits Accipiter gave for the person.
    pub(crate) limits: QueryLimits,
    /// The queries that wait, by their number, each with what wakes it. A query keeps its number
    /// when Accipiter rejects it, which puts it before all those that never left.
    waiting: BTreeMap<u64, Arc<Notify>>,
    /// The number of the next query.
    next: u64,
    /// The queries in Accipiter.
    in_accipiter: usize,
    /// When each query of the last 60 seconds left, the oldest first.
    left: VecDeque<MonotonicInstant>,
    /// Until when Accipiter asked to wait.
    held_until: Option<MonotonicInstant>,
}

impl PersonQueue {
    /// The queue of a person of `limits`, with no query.
    pub(crate) const fn new(limits: QueryLimits) -> Self {
        Self {
            limits,
            waiting: BTreeMap::new(),
            next: 0,
            in_accipiter: 0,
            left: VecDeque::new(),
            held_until: None,
        }
    }

    /// How many queries wait.
    pub(crate) fn length(&self) -> usize {
        self.waiting.len()
    }

    /// Whether at `now` nothing is left to remember: no query left in the last 60 seconds and
    /// Accipiter asks for no wait.
    pub(crate) fn is_forgotten(&mut self, now: MonotonicInstant) -> bool {
        forget_old(&mut self.left, now);
        self.left.is_empty() && self.wait_asked(now).is_none()
    }

    /// Adds one more query at `now`, with `servers_alive` servers alive: it leaves for Accipiter at
    /// once when none waits before it and there is room, and waits at the end otherwise. Gives its
    /// number and, when it waits, what wakes it.
    pub(crate) fn join(
        &mut self,
        now: MonotonicInstant,
        servers_alive: NonZeroU32,
    ) -> (u64, Option<Arc<Notify>>) {
        let number = self.next;
        self.next += 1;
        if self.waiting.is_empty() && self.room(now, servers_alive) == Room::Now {
            self.leave(number, now);
            return (number, None);
        }
        (number, Some(self.wait_at(number)))
    }

    /// Makes the query `number` wait at its place, and gives what wakes it.
    fn wait_at(&mut self, number: u64) -> Arc<Notify> {
        let wakes = Arc::new(Notify::new());
        self.waiting.insert(number, Arc::clone(&wakes));
        wakes
    }

    /// What is left at `now` of the wait Accipiter asked for.
    fn wait_asked(&self, now: MonotonicInstant) -> Option<Duration> {
        self.held_until?
            .duration_since(now)
            .filter(|left| !left.is_zero())
    }

    /// Whether the first query that waits may leave at `now`, with `servers_alive` servers alive.
    pub(crate) fn room(&mut self, now: MonotonicInstant, servers_alive: NonZeroU32) -> Room {
        forget_old(&mut self.left, now);
        if let Some(wait) = self.wait_asked(now) {
            return Room::After(wait);
        }
        if self.in_accipiter >= self.limits.at_once(servers_alive) {
            return Room::WhenOneEnds;
        }
        if self.left.len() < self.limits.per_minute(servers_alive) {
            return Room::Now;
        }
        let oldest = self.left.front().copied().unwrap_or(now);
        let age = now.duration_since(oldest).unwrap_or_default();
        Room::After(WINDOW.saturating_sub(age))
    }

    /// Whether the query `number` is the first of those that wait.
    pub(crate) fn is_first(&self, number: u64) -> bool {
        self.waiting
            .first_key_value()
            .is_some_and(|(first, _)| *first == number)
    }

    /// Wakes the first query that waits, so that it looks at whether it may leave.
    fn wake_first(&self) {
        if let Some((_, wakes)) = self.waiting.first_key_value() {
            wakes.notify_one();
        }
    }

    /// The query `number` leaves for Accipiter at `now`.
    pub(crate) fn leave(&mut self, number: u64, now: MonotonicInstant) {
        self.waiting.remove(&number);
        self.in_accipiter += 1;
        self.left.push_back(now);
        self.wake_first();
    }

    /// The query `number` waits no more: it was cancelled.
    pub(crate) fn cancel(&mut self, number: u64) {
        self.waiting.remove(&number);
        self.wake_first();
    }

    /// A query in Accipiter ended.
    pub(crate) fn end(&mut self) {
        self.in_accipiter = self.in_accipiter.saturating_sub(1);
        self.wake_first();
    }

    /// Accipiter rejected the query `number` for a limit: it waits again at its place, and none
    /// leaves before `wait` passed, or what is left of a longer one. Gives what wakes it.
    pub(crate) fn reject(
        &mut self,
        number: u64,
        now: MonotonicInstant,
        wait: Duration,
    ) -> Arc<Notify> {
        self.in_accipiter = self.in_accipiter.saturating_sub(1);
        if self.wait_asked(now).is_none_or(|left| left < wait) {
            self.held_until = now.checked_add(wait);
        }
        self.wait_at(number)
    }
}
