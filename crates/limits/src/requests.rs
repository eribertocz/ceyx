//! The requests of each person per sliding 60 seconds, and of each person and declared program
//! through the program door (ADM-5.1), counted against this server's share (ADM-5.3), with the
//! wait of a refusal computed as SGN-3.19 does (ADM-5.7).

use std::collections::{BTreeMap, VecDeque};
use std::num::NonZeroU32;
use std::sync::Mutex;
use std::time::Duration;

use ceyx_clock_and_randomness::MonotonicInstant;
use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};

use crate::share::share_of;

/// The sliding window the requests are counted in: 60 seconds (ADM-5.1).
pub(crate) const WINDOW: Duration = Duration::from_mins(1);

/// A person, by the issuer and the subject that name them (SGN-3.7).
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct PersonKey {
    /// The issuer, `iss`.
    issuer: String,
    /// The subject, `sub`.
    subject: String,
}

impl PersonKey {
    /// The person `subject` of `issuer`.
    ///
    /// ```
    /// use ceyx_limits::PersonKey;
    ///
    /// let person = PersonKey::new("https://id.example.com", "ana");
    /// assert_eq!(person, PersonKey::new("https://id.example.com", "ana"));
    /// assert_ne!(person, PersonKey::new("https://other.example.com", "ana"));
    /// assert_eq!(format!("{person:?}"), "PersonKey");
    /// ```
    #[must_use]
    pub fn new(issuer: &str, subject: &str) -> Self {
        Self {
            issuer: issuer.to_owned(),
            subject: subject.to_owned(),
        }
    }
}

impl std::fmt::Debug for PersonKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("PersonKey")
    }
}

/// The program a token of the program door declares (CON-28).
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DeclaredProgram(String);

impl DeclaredProgram {
    /// The program named `name`.
    ///
    /// ```
    /// use ceyx_limits::DeclaredProgram;
    ///
    /// let program = DeclaredProgram::new("reports");
    /// assert_eq!(program, DeclaredProgram::new("reports"));
    /// assert_eq!(format!("{program:?}"), "DeclaredProgram");
    /// ```
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self(name.to_owned())
    }
}

impl std::fmt::Debug for DeclaredProgram {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("DeclaredProgram")
    }
}

/// Who a request is counted for (ADM-5.1).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Requester {
    /// A person through the web door: their session.
    Person(PersonKey),
    /// A person and the program they declared, through the program door: their token.
    Program(PersonKey, DeclaredProgram),
}

/// The two limits of requests per sliding 60 seconds, before they are shared (ADM-5.1,
/// CFG-7.1, CFG-7.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RequestLimits {
    /// The requests of a person through the web door, `limits.requests_per_minute`.
    pub person: u32,
    /// The requests of a person and a declared program, `limits.program_requests_per_minute`.
    pub program: u32,
}

impl RequestLimits {
    /// The limit `requester` is counted against.
    const fn of(self, requester: &Requester) -> u32 {
        match requester {
            Requester::Person(_) => self.person,
            Requester::Program(..) => self.program,
        }
    }
}

/// The instants of the requests counted in the last 60 seconds, oldest first, by requester.
#[derive(Debug, Default)]
struct Windows {
    /// The windows of each requester.
    by_requester: BTreeMap<Requester, VecDeque<MonotonicInstant>>,
    /// When every window was last cleared of its old instants.
    swept: Option<MonotonicInstant>,
}

/// Whether `instant` is outside the window that ends at `now`.
fn is_old(instant: MonotonicInstant, now: MonotonicInstant) -> bool {
    now.duration_since(instant).is_some_and(|age| age >= WINDOW)
}

/// Forgets the instants of `window` that are outside the window that ends at `now`.
pub(crate) fn forget_old(window: &mut VecDeque<MonotonicInstant>, now: MonotonicInstant) {
    while window.front().is_some_and(|oldest| is_old(*oldest, now)) {
        window.pop_front();
    }
}

impl Windows {
    /// Forgets, at most once in a window, every requester whose last request is outside it,
    /// so that memory holds only those who asked in the last 60 seconds.
    fn sweep(&mut self, now: MonotonicInstant) {
        if self.swept.is_some_and(|swept| !is_old(swept, now)) {
            return;
        }
        self.by_requester.retain(|_, window| {
            forget_old(window, now);
            !window.is_empty()
        });
        self.swept = Some(now);
    }
}

/// The counts of the requests on one server (ADM-5.1, ADM-5.3). It lives as long as the
/// process, in memory only: nothing is written to storage per request.
#[derive(Debug)]
pub struct RequestLimiter {
    /// The limits, before they are shared.
    limits: RequestLimits,
    /// The windows of the requesters.
    windows: Mutex<Windows>,
}

impl RequestLimiter {
    /// The counts of the limits `limits`, with no request counted yet.
    ///
    /// ```
    /// use std::num::NonZeroU32;
    ///
    /// use ceyx_clock_and_randomness::{Clock, ManualClock, WallTime};
    /// use ceyx_limits::{PersonKey, RequestLimiter, RequestLimits, Requester};
    ///
    /// let limiter = RequestLimiter::new(RequestLimits { person: 1, program: 1 });
    /// let now = ManualClock::new(WallTime::from_unix_nanoseconds(0)).monotonic();
    /// let ana = Requester::Person(PersonKey::new("https://id.example.com", "ana"));
    /// let luis = Requester::Person(PersonKey::new("https://id.example.com", "luis"));
    /// assert!(limiter.count(&ana, now, NonZeroU32::MIN).is_ok());
    /// assert!(limiter.count(&luis, now, NonZeroU32::MIN).is_ok());
    /// assert!(limiter.count(&ana, now, NonZeroU32::MIN).is_err());
    /// ```
    #[must_use]
    pub fn new(limits: RequestLimits) -> Self {
        Self {
            limits,
            windows: Mutex::new(Windows::default()),
        }
    }

    /// Counts at `now` one request of `requester`, against this server's share of its limit
    /// when `servers_alive` servers are alive (ADM-5.3).
    ///
    /// ```
    /// use std::num::NonZeroU32;
    /// use std::time::Duration;
    ///
    /// use ceyx_clock_and_randomness::{Clock, ManualClock, WallTime};
    /// use ceyx_limits::{PersonKey, RequestLimiter, RequestLimits, Requester};
    ///
    /// let limiter = RequestLimiter::new(RequestLimits { person: 1, program: 1 });
    /// let ana = Requester::Person(PersonKey::new("https://id.example.com", "ana"));
    /// let clock = ManualClock::new(WallTime::from_unix_nanoseconds(0));
    /// let count = || limiter.count(&ana, clock.monotonic(), NonZeroU32::MIN);
    /// assert_eq!(count(), Ok(()));
    /// clock.advance(Duration::from_secs(20));
    /// let refusal = count().unwrap_err();
    /// assert_eq!(refusal.code_text(), "CYX_ADM_TOO_MANY_REQUESTS");
    /// assert_eq!(refusal.retry_after_seconds().unwrap().get(), 40);
    /// clock.advance(Duration::from_secs(40));
    /// assert_eq!(count(), Ok(()));
    /// ```
    ///
    /// # Errors
    ///
    /// `CYX_ADM_TOO_MANY_REQUESTS` when `requester` already has as many requests in the last
    /// 60 seconds as the share; its wait is the whole seconds, rounded up, until the oldest of
    /// them is 60 seconds old, at least 1 and at most 60 (ADM-5.2, ADM-5.7). The refused request
    /// is not counted (ADM-5.6). `CYX_INTERNAL` when the counts cannot be held.
    pub fn count(
        &self,
        requester: &Requester,
        now: MonotonicInstant,
        servers_alive: NonZeroU32,
    ) -> Result<(), Failure> {
        let share = share_of(self.limits.of(requester), servers_alive);
        let mut windows = self.windows.lock().map_err(|_| Failure::internal())?;
        windows.sweep(now);
        let window = windows.by_requester.entry(requester.clone()).or_default();
        forget_old(window, now);
        let counted = u32::try_from(window.len()).unwrap_or(u32::MAX);
        if counted >= share {
            let oldest = window.front().copied().unwrap_or(now);
            let age = now.duration_since(oldest).unwrap_or_default();
            return Err(too_many(WINDOW.saturating_sub(age)));
        }
        window.push_back(now);
        Ok(())
    }

    /// How many requesters the counts hold.
    #[cfg(test)]
    pub(crate) fn requesters(&self) -> usize {
        self.windows
            .lock()
            .map_or(0, |windows| windows.by_requester.len())
    }
}

/// `CYX_ADM_TOO_MANY_REQUESTS` with the wait `wait` (ADM-5.7).
fn too_many(wait: Duration) -> Failure {
    Failure::retry_after(RetryAfterErrorCode::ADM_TOO_MANY_REQUESTS, wait_of(wait))
}

/// `wait` rounded up to whole seconds, at least 1 and at most 60 (ADM-5.7).
pub(crate) fn wait_of(wait: Duration) -> RetryAfterSeconds {
    let seconds = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
    let seconds = seconds.min(WINDOW.as_secs());
    RetryAfterSeconds::at_least_one(u32::try_from(seconds).unwrap_or(u32::MAX))
}
