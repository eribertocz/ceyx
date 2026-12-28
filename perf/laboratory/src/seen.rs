//! What the laboratory saw, for the case that reads it. No token is kept: only whether it was
//! the expected one.

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::Serialize;
use tokio::time::Instant;

use crate::case::Limits;
use crate::operation::Operation;
use crate::problem::Problem;

/// The time in which the requests of a person are counted (Accipiter LIM-4.2).
const WINDOW: Duration = Duration::from_mins(1);

/// What the laboratory saw, as the control address answers it.
#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct Seen {
    /// The requests of each function, by person; those without a token are of nobody, `-`.
    requests: BTreeMap<Operation, BTreeMap<String, u64>>,
    /// The most requests of each person that were being answered at once, of those that count in
    /// the limits.
    most_at_once: BTreeMap<String, usize>,
    /// The requests the limits refused, by person.
    over_limit: BTreeMap<String, u64>,
    /// The requests the caller left before their end or cancelled, by function.
    cancelled: BTreeMap<Operation, u64>,
    /// The requests whose token was not an expected one.
    unexpected_tokens: u64,
}

/// The requests of a person in course and in the last minute.
#[derive(Debug, Default)]
struct Course {
    /// When each request admitted in the last minute came.
    recent: VecDeque<Instant>,
    /// The requests being answered.
    now: usize,
}

/// What was seen and what is in course, behind one lock.
#[derive(Debug, Default)]
struct Books {
    /// What was seen.
    seen: Seen,
    /// How many times everything seen was forgotten.
    times_forgotten: u64,
    /// The requests in course, by person.
    courses: BTreeMap<String, Course>,
}

/// The books of the laboratory, shared by every request.
#[derive(Clone, Debug, Default)]
pub(crate) struct Watch(Arc<Mutex<Books>>);

impl Watch {
    /// The books; a thread that stopped while it held them does not close them.
    fn books(&self) -> MutexGuard<'_, Books> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What was seen until now.
    pub(crate) fn seen(&self) -> Seen {
        self.books().seen.clone()
    }

    /// Forgets everything seen; the requests in course go on.
    pub(crate) fn forget(&self) {
        let mut books = self.books();
        books.seen = Seen::default();
        books.times_forgotten += 1;
        for course in books.courses.values_mut() {
            course.recent.clear();
        }
    }

    /// Writes down a request of `operation` by `person`.
    pub(crate) fn came(&self, operation: Operation, person: &str) {
        let mut books = self.books();
        let people = books.seen.requests.entry(operation).or_default();
        *people.entry(person.to_owned()).or_default() += 1;
    }

    /// Writes down a request whose token was not an expected one.
    pub(crate) fn unexpected_token(&self) {
        self.books().seen.unexpected_tokens += 1;
    }

    /// How many times everything seen was forgotten.
    pub(crate) fn times_forgotten(&self) -> u64 {
        self.books().times_forgotten
    }

    /// Writes down that the caller left a request of `operation`, unless it came before what was
    /// seen was last forgotten: `since` is how many times it was when the request came.
    pub(crate) fn cancelled(&self, operation: Operation, since: u64) {
        let mut books = self.books();
        if books.times_forgotten == since {
            *books.seen.cancelled.entry(operation).or_default() += 1;
        }
    }

    /// Admits a request of `person` within `limits`, or says which one refuses it.
    pub(crate) fn admit(&self, person: &str, limits: &Limits) -> Result<Turn, Problem> {
        let now = Instant::now();
        let mut books = self.books();
        let course = books.courses.entry(person.to_owned()).or_default();
        while course
            .recent
            .front()
            .is_some_and(|came| now.duration_since(*came) >= WINDOW)
        {
            course.recent.pop_front();
        }
        let refusal = if course.recent.len() >= limits.per_minute() {
            let oldest = course.recent.front().copied().unwrap_or(now);
            let left = WINDOW.saturating_sub(now.duration_since(oldest));
            // Rounded up, and never zero (Accipiter LIM-4.2).
            Some(Problem::of("ACC_LIM_RATE").after(left.as_secs() + 1))
        } else if course.now >= limits.at_once() {
            Some(Problem::of("ACC_LIM_CONCURRENCY"))
        } else {
            None
        };
        if let Some(problem) = refusal {
            *books.seen.over_limit.entry(person.to_owned()).or_default() += 1;
            return Err(problem);
        }
        course.recent.push_back(now);
        course.now += 1;
        let at_once = course.now;
        let most = books
            .seen
            .most_at_once
            .entry(person.to_owned())
            .or_default();
        *most = at_once.max(*most);
        Ok(Turn {
            watch: self.clone(),
            person: person.to_owned(),
        })
    }

    /// The requests of `person` in the last minute and those in course.
    pub(crate) fn usage(&self, person: &str) -> (usize, usize) {
        let now = Instant::now();
        self.books().courses.get(person).map_or((0, 0), |course| {
            let recent = course.recent.iter();
            let counted = recent.filter(|came| now.duration_since(**came) < WINDOW);
            (counted.count(), course.now)
        })
    }
}

/// The place of a request among those of its person, until its last byte.
#[derive(Debug)]
pub(crate) struct Turn {
    /// The books it is written in.
    watch: Watch,
    /// The person.
    person: String,
}

impl Drop for Turn {
    fn drop(&mut self) {
        if let Some(course) = self.watch.books().courses.get_mut(&self.person) {
            course.now = course.now.saturating_sub(1);
        }
    }
}
