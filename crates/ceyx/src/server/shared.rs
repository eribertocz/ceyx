//! What every request and every round of one server share, for the life of its process: the
//! store and the ports, the keys of the sessions, the index of sessions, the feed, the sessions
//! held in memory and those kept renewed, the issuers, the event streams, the recorder of the
//! activity log, the metrics, the servers alive, the state of the library, the work the server holds
//! at once, the queues of the queries of each person, and what Viewing keeps.

use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;

use ceyx_activity_log::record::Recorder;
use ceyx_clock_and_randomness::{Clock, MonotonicInstant, Randomness};
use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::generated::Uuid;
use ceyx_events::EventStreams;
use ceyx_index::session::SessionIndex;
use ceyx_limits::{PersonQueues, ServerLoad, ServersAlive};
use ceyx_roles::RoleGrants;
use ceyx_sign_in::attempt::ProviderCalls;
use ceyx_sign_in::session::Sessions;
use ceyx_sign_in::sign_out::SeenLogoutTokens;
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::session::{HeldSessions, SealedSteps};
use ceyx_telemetry::Metrics;
use tokio::sync::{Mutex as AsyncMutex, RwLock, watch};

use super::issuer::{IssuerSource, KnownIssuer, KnownIssuers};
use super::library_state::LibraryState;
use super::proving::Proving;
use super::renewing::RenewedSessions;
use super::settings::ServerValues;
use super::viewing::ViewingState;
use super::watched_store::WatchedStore;

/// The wait of `CYX_STO_UNAVAILABLE`, in seconds (STO-4.16).
const UNAVAILABLE_WAIT: u32 = 5;

/// The feed of the server: present until it wrote "leaving" (STO-7.8). A request holds it
/// shared while it runs; the stop takes it whole once the requests in course are done.
///
/// The writer lives as long as the process, for the routes of the library borrow it for as long
/// as what it writes to.
pub(crate) type HeldFeed = RwLock<Option<&'static AsyncMutex<FeedWriter<'static>>>>;

/// What one server shares.
pub(crate) struct Shared {
    /// The store, noting the damage its reads find (CON-67.5).
    pub(crate) store: &'static WatchedStore,
    /// The proofs of storage and the read-only mode they decide (STO-4.2, ADM-6.6).
    pub(crate) proving: Proving,
    /// The clock port.
    pub(crate) clock: &'static dyn Clock,
    /// The same clock port, shared.
    pub(crate) clock_port: Arc<dyn Clock>,
    /// The randomness port.
    pub(crate) randomness: &'static dyn Randomness,
    /// The feed identity of the start (STO-5.1).
    pub(crate) server: Uuid,
    /// The settings read at start.
    pub(crate) values: ServerValues,
    /// Which group gives which role (SGN-6).
    pub(crate) grants: RoleGrants,
    /// The calls to the identity provider (SGN-2.2).
    pub(crate) calls: Arc<dyn ProviderCalls>,
    /// The issuers as the server knows them apart from the attempts of sign-in (SGN-2.2).
    pub(crate) issuers: KnownIssuers,
    /// The index of sessions (SGN-4.10).
    pub(crate) index: SessionIndex,
    /// The feed of the server.
    pub(crate) feed: HeldFeed,
    /// The sessions held in memory (STO-7.7).
    pub(crate) memory: AsyncMutex<HeldSessions>,
    /// The sessions whose access tokens this server keeps renewed (SGN-5.3).
    pub(crate) renewing: RenewedSessions,
    /// The logout tokens seen (CON-45.8).
    pub(crate) seen: SeenLogoutTokens,
    /// The event streams (CON-14).
    pub(crate) streams: Arc<EventStreams>,
    /// What the library, Administration and Maintenance use.
    pub(crate) library: LibraryState,
    /// The one writer of the server's chain of the activity log, for the life of the process,
    /// which the stop closes (STO-8.1, STO-8.3).
    pub(crate) recorder: Recorder<'static>,
    /// The metrics the server is built with (ADM-6.4, CON-15.9).
    pub(crate) metrics: Metrics,
    /// The servers alive for this one, which the rounds of the feeds keep and whose number
    /// gives this server's share of the limits of requests (STO-7.5, ADM-5.3).
    pub(crate) alive: Arc<ServersAlive<Uuid>>,
    /// The work the server holds at once, and what it refuses (PRF-6.1 to PRF-6.13).
    pub(crate) load: Arc<ServerLoad>,
    /// The queue of the queries of each person to Accipiter (PRF-6.15).
    pub(crate) queues: Arc<PersonQueues>,
    /// Accipiter, and what Viewing keeps.
    pub(crate) viewing: ViewingState,
    /// Whether the server is stopping (ADM-8.6).
    pub(crate) stopping: watch::Sender<bool>,
    /// The requests in course, and the writes that go on without theirs (ADM-8.6, STO-3.17).
    pub(crate) in_course: AtomicUsize,
}

impl Shared {
    /// The sealed steps of the server (STO-7.6).
    pub(crate) fn sealed_steps(&self) -> SealedSteps<'_> {
        SealedSteps {
            store: self.store,
            keys: &self.values.keys,
            clock: self.clock,
            randomness: self.randomness,
            server: self.server.clone(),
        }
    }

    /// The sessions of the server (SGN-4).
    pub(crate) fn sessions(&self) -> Sessions<'_> {
        Sessions {
            steps: self.sealed_steps(),
            index: &self.index,
            limits: self.values.session_limits,
            issuers: &self.values.issuers,
        }
    }

    /// The place among the entries of the one whose issuer is `issuer`, by exact text, or `None`
    /// when none is (SGN-1.4, REL-5.6).
    pub(crate) fn entry_of(&self, issuer: &str) -> Option<usize> {
        self.values
            .entries
            .iter()
            .position(|entry| entry.identity.issuer == issuer)
    }

    /// Reads the issuer of the entry `index` again when it is due (SGN-2.2, [`KnownIssuer::refresh`]).
    ///
    /// # Errors
    ///
    /// The failure of the read, when nothing is held after it; `CYX_INTERNAL` when there is no such
    /// entry.
    pub(crate) async fn refresh_issuer(&self, index: usize) -> Result<&KnownIssuer, Failure> {
        let known = self.issuers.of(index).ok_or_else(Failure::internal)?;
        let entry = self
            .values
            .entries
            .get(index)
            .ok_or_else(Failure::internal)?;
        let source = IssuerSource {
            calls: self.calls.as_ref(),
            issuer: &entry.identity.issuer,
            groups_from: entry.identity.groups_from,
            clock: self.clock,
        };
        known.refresh(&source).await.map(|()| known)
    }

    /// The start of the last complete round, `None` before the first.
    pub(crate) fn last_complete_round(&self) -> Option<MonotonicInstant> {
        self.library.following.last_complete()
    }

    /// Whether the server is stopping (ADM-8.6).
    pub(crate) fn is_stopping(&self) -> bool {
        *self.stopping.borrow()
    }

    /// Says that the server is stopping: from now on it is "not ready", and what it does on its
    /// own ends (ADM-8.6).
    pub(crate) fn begin_stopping(&self) {
        self.stopping.send_replace(true);
    }

    /// Waits for `duration` between two turns of a work the server does on its own, or less when
    /// the server begins to stop.
    pub(crate) async fn pause(&self, duration: Duration) {
        let mut stopping = self.stopping.subscribe();
        tokio::select! {
            () = self.clock.sleep(duration) => {}
            _ = stopping.wait_for(|stopping| *stopping) => {}
        }
    }
}

/// The failure of a request that needs the feed after the server wrote "leaving":
/// `CYX_STO_UNAVAILABLE`, to be asked again of another server (STO-4.16).
pub(crate) fn feed_left() -> Failure {
    RetryAfterSeconds::new(UNAVAILABLE_WAIT).map_or_else(Failure::internal, |wait| {
        Failure::retry_after(RetryAfterErrorCode::STO_UNAVAILABLE, wait)
    })
}
