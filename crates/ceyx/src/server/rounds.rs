//! The work a server does on its own while it serves: its index started, then a round of the
//! feeds every 2 seconds (STO-5.3), whose records reach the index of sessions, the library and
//! the event streams (SGN-4.10, STO-5.2, CON-14.12, CON-14.13) and whose signs of life tell
//! which servers are alive (STO-7.5); its own sign of life when it is due; and each issuer read
//! again when it is due (SGN-2.2). All stop once the server is stopping (ADM-8.6). Every wait
//! is a sleep of the clock port (ENG-4.2).

use std::time::Duration;

use ceyx_clock_and_randomness::Clock;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::Uuid;
use ceyx_http_server::CURRENT_VERSION;
use ceyx_index::follow::{FeedSink, Follower};
use ceyx_index::session::SealedView;
use ceyx_limits::ServersAlive;
use ceyx_storage::feed::{FeedRecord, Version};
use ceyx_storage::sequence::StepPlace;
use ceyx_storage::store::is_read_only;
use tokio::task::JoinSet;

use super::fail_closed::NamedSteps;
use super::handlers::ServerPorts;
use super::index_start::{begin, store_bundles};
use super::shared::{Shared, feed_left};
use super::sign_of_life::sign_of_life;

/// How often the feeds are followed (STO-5.3).
const ROUND_EVERY: Duration = Duration::from_secs(2);

/// How often each issuer is looked at; it is read again only when none is held or its keys must
/// be refreshed (SGN-2.2).
const ISSUER_EVERY: Duration = Duration::from_secs(30);

/// What every record of the feeds reaches, as one sink of the follower.
struct Sinks(&'static Shared);

impl Sinks {
    /// The sinks that take every record, in their order.
    fn each(&self) -> [&dyn FeedSink; 5] {
        let shared = self.0;
        [
            &shared.index,
            &shared.library.index,
            &shared.library.condemned,
            &*shared.streams,
            &shared.library.following,
        ]
    }
}

impl FeedSink for Sinks {
    fn record(&self, feed: &Uuid, place: &StepPlace, records: &[FeedRecord]) {
        for sink in self.each() {
            sink.record(feed, place, records);
        }
        note_alive(&self.0.alive, feed, records, self.0.clock);
    }

    fn settled(&self, place: &StepPlace) {
        for sink in self.each() {
            sink.settled(place);
        }
    }
}

/// Notes in `alive` what `records` of `feed` say of its server: a sign of life keeps it alive
/// from now, by the clock `clock`, and `leaving` or `closed` ends it (STO-7.5, STO-7.8).
fn note_alive(alive: &ServersAlive<Uuid>, feed: &Uuid, records: &[FeedRecord], clock: &dyn Clock) {
    for record in records {
        if matches!(record, FeedRecord::Alive { .. }) {
            alive.seen(feed, clock.monotonic());
        } else if record.ends_the_feed() {
            alive.left(feed);
        }
    }
}

/// Whether a round that answered `outcome` completed: it did when every step answered, even
/// when a step was damaged (`CYX_STO_CORRUPT`), or when only the read-only mode ended it: a
/// round writes void steps and closes feeds after it read every feed (STO-5.8, STO-5.9), so
/// a read-only server follows them and stays ready (ADM-6.6).
fn completed(outcome: &Result<(), Failure>) -> bool {
    outcome.as_ref().err().is_none_or(|failure| {
        is_read_only(failure) || *failure == Failure::new(ErrorCode::STO_CORRUPT)
    })
}

/// What a server keeps between its rounds.
struct Rounds<'view> {
    /// What the server shares.
    shared: &'static Shared,
    /// The follower of the feeds.
    follower: Follower<'view>,
    /// Whether the condemned names must be read again (STO-9.5).
    condemned_due: bool,
    /// The versions alive when the stored files of the application were last read.
    versions: Vec<Version>,
    /// The steps a feed could not be followed past that the technical log named (STO-5.17).
    named: NamedSteps,
}

impl Rounds<'_> {
    /// One round: this server's sign of life when due, the feeds followed, then what they
    /// named read and told (STO-5.3, STO-7.5, STO-7.7). A round is complete once the index
    /// holds everything the feeds named: only then the server is loaded, and the index answers
    /// for 10 seconds more (STO-5.10, STO-5.16). A failure is met again at the next round.
    async fn run(&mut self) {
        let shared = self.shared;
        let started = shared.clock.monotonic();
        let _ = write_sign_of_life(shared).await;
        let followed = self.follower.round(&Sinks(shared)).await;
        shared.library.following.reached(&self.follower);
        self.named.log(&shared.not_followed());
        let positions = self.follower.positions();
        let held = [
            followed,
            self.read_library().await,
            self.read_condemned().await,
            read_sessions(shared).await,
        ];
        self.read_application().await;
        if held.iter().all(completed) && shared.library.start.loaded().is_ok() {
            shared.library.following.completed(started, positions);
        }
    }

    /// Tells the streams what each act noted changed, from the state the index holds before
    /// it, then reads into the index every step the feeds named (CON-14.13, STO-5.8).
    ///
    /// # Errors
    ///
    /// The failures of [`ceyx_events::EventStreams::read_noted_acts`] and of
    /// [`ceyx_index::library::LibraryIndex::read_named`].
    async fn read_library(&self) -> Result<(), Failure> {
        let library = &self.shared.library;
        let _applying = library.applying.lock().await;
        let ports = ServerPorts(self.shared);
        self.shared.streams.read_noted_acts(&ports).await?;
        library
            .index
            .read_named(self.shared.store, &library.forms)
            .await
    }

    /// Reads the condemned names again when a step of cleaning was noticed, or when the last
    /// read failed (STO-9.5).
    ///
    /// # Errors
    ///
    /// The failures of [`ceyx_index::condemned::CondemnedNames::read`].
    async fn read_condemned(&mut self) -> Result<(), Failure> {
        let condemned = &self.shared.library.condemned;
        let read = if self.condemned_due {
            condemned.read(self.shared.store).await
        } else {
            condemned.read_if_noticed(self.shared.store).await
        };
        self.condemned_due = read.is_err();
        read
    }

    /// Reads the stored files of the application again when the versions alive changed: a new
    /// version stored its own before it served (ADM-11.1, CON-59.3). A read that fails is made
    /// again at the next round.
    async fn read_application(&mut self) {
        let mut versions: Vec<Version> = self
            .shared
            .library
            .following
            .alive()
            .into_iter()
            .map(|server| server.version)
            .collect();
        versions.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        versions.dedup();
        if versions == self.versions {
            return;
        }
        let application = &self.shared.library.application;
        if application.refresh(self.shared.store).await.is_ok() {
            self.versions = versions;
        }
    }
}

/// Reads the sessions the feeds named, and tells the sessions held in memory and the streams of
/// what changed (SGN-4.10, STO-7.7, CON-14.12).
///
/// # Errors
///
/// The failure of [`ceyx_index::session::SessionIndex::read_named`].
async fn read_sessions(shared: &Shared) -> Result<(), Failure> {
    let steps = shared.sealed_steps();
    let read = shared.index.read_named(&steps).await;
    {
        let mut memory = shared.memory.lock().await;
        let _ = shared.index.tell(&mut memory);
    }
    let _ = shared.streams.read_noted(&steps).await;
    read
}

/// Writes this server's sign of life in its feed when it is due (STO-7.5).
///
/// # Errors
///
/// `CYX_STO_UNAVAILABLE` once the server wrote "leaving"; the failure of the feed: it is due
/// again at the next round.
async fn write_sign_of_life(shared: &Shared) -> Result<(), Failure> {
    let kept = shared.feed.read().await;
    let mut feed = kept.as_ref().ok_or_else(feed_left)?.lock().await;
    if !feed.sign_of_life_due() {
        return Ok(());
    }
    let sign = sign_of_life(
        Version::from(CURRENT_VERSION),
        shared.library.settings.hash.clone(),
    )?;
    feed.write(vec![sign]).await.failure.map_or(Ok(()), Err)
}

/// Starts the index of `shared`, then follows the feeds until it is stopping. `is_stored` says
/// whether the files of its browser application are stored; otherwise they are before the index
/// loads (STO-11.7). A start that fails is made again after the time of a round.
pub(crate) async fn follow_feeds(shared: &'static Shared, mut is_stored: bool) {
    let view = SealedView::new(shared.store, &shared.values.keys, shared.randomness);
    let sinks = Sinks(shared);
    let mut rounds: Option<Rounds<'_>> = None;
    while !shared.is_stopping() {
        is_stored = is_stored || store_bundles(shared).await.is_ok();
        match &mut rounds {
            Some(rounds) => rounds.run().await,
            None if is_stored => {
                if let Ok(follower) = begin(shared, &view, &sinks).await {
                    let mut begun = Rounds {
                        shared,
                        follower,
                        condemned_due: false,
                        versions: Vec::new(),
                        named: NamedSteps::default(),
                    };
                    begun.run().await;
                    rounds = Some(begun);
                }
            }
            None => {}
        }
        shared.clock.sleep(ROUND_EVERY).await;
    }
}

/// Reads each issuer at start, and again whenever it is due, until `shared` is stopping (SGN-2.2,
/// ADM-6.1), each by itself, so that one that does not answer delays no other (REL-5.1).
pub(crate) async fn keep_issuers(shared: &'static Shared) {
    let mut kept = JoinSet::new();
    for index in 0..shared.values.entries.len() {
        kept.spawn(keep_issuer(shared, index));
    }
    kept.join_all().await;
}

/// Reads the issuer of the entry `index` as [`keep_issuers`] says.
async fn keep_issuer(shared: &'static Shared, index: usize) {
    while !shared.is_stopping() {
        let _ = shared.refresh_issuer(index).await;
        shared.clock.sleep(ISSUER_EVERY).await;
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use ceyx_clock_and_randomness::{Clock, ManualClock, WallTime};
    use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterErrorCode, RetryAfterSeconds};
    use ceyx_contracts::generated::{Identity, Uuid};
    use ceyx_limits::ServersAlive;
    use ceyx_storage::feed::{FeedRecord, Layout, Version};

    use super::{completed, note_alive};

    /// The feed of server `number`.
    fn feed(number: u8) -> Uuid {
        Uuid::parse(&format!("01938f2a-0000-7000-8000-0000000000{number:02x}")).unwrap()
    }

    /// An invented sign of life.
    fn alive_record() -> FeedRecord {
        FeedRecord::Alive {
            version: Version::parse("0.2.0").unwrap(),
            layouts: vec![Layout::new(1).unwrap()],
            contracts: Vec::new(),
            configuration: Identity::parse(&format!("sha256:{}", "7".repeat(64))).unwrap(),
        }
    }

    #[test]
    fn adm_5_3_a_sign_of_life_read_keeps_a_server_alive_for_90_seconds_and_leaving_ends_it() {
        let clock = ManualClock::new(WallTime::from_unix_nanoseconds(0));
        let alive = ServersAlive::new(feed(1));
        note_alive(&alive, &feed(1), &[alive_record()], &clock);
        note_alive(&alive, &feed(2), &[alive_record()], &clock);
        note_alive(&alive, &feed(3), &[alive_record()], &clock);
        assert_eq!(alive.count(clock.monotonic()).get(), 3);
        note_alive(&alive, &feed(3), &[FeedRecord::Leaving], &clock);
        assert_eq!(alive.count(clock.monotonic()).get(), 2);
        clock.advance(Duration::from_secs(91));
        assert_eq!(alive.count(clock.monotonic()).get(), 1);
    }

    #[test]
    fn sto_5_10_a_round_with_a_damaged_step_completes_and_a_failed_one_does_not() {
        assert!(completed(&Ok(())));
        assert!(completed(&Err(Failure::new(ErrorCode::STO_CORRUPT))));
        assert!(!completed(&Err(Failure::internal())));
        let wait = RetryAfterSeconds::new(60).unwrap();
        let refused = Failure::retry_after(RetryAfterErrorCode::STO_READ_ONLY, wait);
        assert!(completed(&Err(refused)), "ADM-6.6");
    }
}
