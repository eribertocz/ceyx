//! The servers alive for this one (STO-7.5): itself, and each other server whose sign of life
//! it read in the last 90 seconds of its own clock.

use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::sync::Mutex;
use std::time::Duration;

use ceyx_clock_and_randomness::MonotonicInstant;

/// How long a sign of life keeps a server alive for another one (STO-7.5).
const ALIVE_FOR: Duration = Duration::from_secs(90);

/// The servers alive for one server, by the feed that names each (STO-7.5). It is kept in
/// memory only.
#[derive(Debug)]
pub struct ServersAlive<Feed> {
    /// The feed of this server, which is always alive for itself.
    own: Feed,
    /// When the last sign of life of each other feed was read, by this server's clock.
    seen: Mutex<BTreeMap<Feed, MonotonicInstant>>,
}

impl<Feed: Ord + Clone> ServersAlive<Feed> {
    /// The servers alive for the server of the feed `own`: only itself, until it reads a sign of
    /// life of another.
    ///
    /// ```
    /// use ceyx_clock_and_randomness::{Clock, ManualClock, WallTime};
    /// use ceyx_limits::ServersAlive;
    ///
    /// let clock = ManualClock::new(WallTime::from_unix_nanoseconds(0));
    /// let servers = ServersAlive::new("own");
    /// assert_eq!(servers.count(clock.monotonic()).get(), 1);
    /// ```
    #[must_use]
    pub const fn new(own: Feed) -> Self {
        Self {
            own,
            seen: Mutex::new(BTreeMap::new()),
        }
    }

    /// Notes that a sign of life of `feed` was read at `now`.
    ///
    /// ```
    /// use ceyx_clock_and_randomness::{Clock, ManualClock, WallTime};
    /// use ceyx_limits::ServersAlive;
    ///
    /// let clock = ManualClock::new(WallTime::from_unix_nanoseconds(0));
    /// let servers = ServersAlive::new("own");
    /// servers.seen(&"own", clock.monotonic());
    /// servers.seen(&"other", clock.monotonic());
    /// assert_eq!(servers.count(clock.monotonic()).get(), 2);
    /// ```
    pub fn seen(&self, feed: &Feed, now: MonotonicInstant) {
        if *feed == self.own {
            return;
        }
        if let Ok(mut seen) = self.seen.lock() {
            seen.insert(feed.clone(), now);
        }
    }

    /// Notes that `feed` ended (`leaving` or `closed`, STO-7.8): its server is no longer alive.
    ///
    /// ```
    /// use ceyx_clock_and_randomness::{Clock, ManualClock, WallTime};
    /// use ceyx_limits::ServersAlive;
    ///
    /// let clock = ManualClock::new(WallTime::from_unix_nanoseconds(0));
    /// let servers = ServersAlive::new("own");
    /// servers.seen(&"other", clock.monotonic());
    /// servers.left(&"other");
    /// assert_eq!(servers.count(clock.monotonic()).get(), 1);
    /// ```
    pub fn left(&self, feed: &Feed) {
        if let Ok(mut seen) = self.seen.lock() {
            seen.remove(feed);
        }
    }

    /// How many servers are alive at `now`: this one, and each other whose sign of life was read
    /// in the last 90 seconds. The others are forgotten.
    ///
    /// ```
    /// use std::time::Duration;
    ///
    /// use ceyx_clock_and_randomness::{Clock, ManualClock, WallTime};
    /// use ceyx_limits::ServersAlive;
    ///
    /// let clock = ManualClock::new(WallTime::from_unix_nanoseconds(0));
    /// let servers = ServersAlive::new("own");
    /// servers.seen(&"other", clock.monotonic());
    /// clock.advance(Duration::from_secs(90));
    /// assert_eq!(servers.count(clock.monotonic()).get(), 2);
    /// clock.advance(Duration::from_secs(1));
    /// assert_eq!(servers.count(clock.monotonic()).get(), 1);
    /// ```
    #[must_use]
    pub fn count(&self, now: MonotonicInstant) -> NonZeroU32 {
        let others = self.seen.lock().map_or(0, |mut seen| {
            seen.retain(|_, at| now.duration_since(*at).is_none_or(|age| age <= ALIVE_FOR));
            seen.len()
        });
        u32::try_from(others)
            .ok()
            .and_then(|others| others.checked_add(1))
            .and_then(NonZeroU32::new)
            .unwrap_or(NonZeroU32::MAX)
    }
}
