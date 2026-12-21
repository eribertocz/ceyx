//! What every request and every round of one server share, for the life of its process: the
//! store and the ports, the keys of the sessions, the index of sessions, the feed, the sessions
//! held in memory and those kept renewed, the issuer, the event streams, the recorder of the
//! activity log, the metrics and the servers alive.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use ceyx_activity_log::record::Recorder;
use ceyx_clock_and_randomness::{Clock, MonotonicInstant, Randomness};
use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::generated::Uuid;
use ceyx_events::EventStreams;
use ceyx_index::session::SessionIndex;
use ceyx_limits::ServersAlive;
use ceyx_roles::RoleGrants;
use ceyx_sign_in::attempt::ProviderCalls;
use ceyx_sign_in::session::Sessions;
use ceyx_sign_in::sign_out::SeenLogoutTokens;
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::session::{HeldSessions, SealedSteps};
use ceyx_storage::store::ObjectStore;
use ceyx_telemetry::Metrics;
use ceyx_web_door::sign_in::ProviderHolder;
use tokio::sync::{Mutex as AsyncMutex, RwLock};

use super::issuer::{IssuerSource, KnownIssuer};
use super::renewing::RenewedSessions;
use super::settings::ServerValues;

/// The wait of `CYX_STO_UNAVAILABLE`, in seconds (STO-4.16).
const UNAVAILABLE_WAIT: u32 = 5;

/// The feed of the server: present until it wrote "leaving" (STO-7.8). A request holds it
/// shared while it runs; the stop takes it whole once the requests in course are done.
pub(crate) type HeldFeed = RwLock<Option<AsyncMutex<FeedWriter<'static>>>>;

/// What one server shares.
pub(crate) struct Shared {
    /// The store.
    pub(crate) store: &'static dyn ObjectStore,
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
    /// The provider as the attempts of sign-in know it (SGN-2.2).
    pub(crate) provider: ProviderHolder,
    /// The issuer as the rest of the server knows it (SGN-2.2).
    pub(crate) issuer: KnownIssuer,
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
    /// The start of the last complete round of the feeds, `None` before the first (STO-5.10).
    pub(crate) complete_round: Mutex<Option<MonotonicInstant>>,
    /// The one writer of the server's chain of the activity log, for the life of the process,
    /// which the stop closes (STO-8.1, STO-8.3).
    pub(crate) recorder: Recorder<'static>,
    /// The metrics the server is built with (ADM-6.4, CON-15.9).
    pub(crate) metrics: Metrics,
    /// The servers alive for this one, which the rounds of the feeds keep and whose number
    /// gives this server's share of the limits of requests (STO-7.5, ADM-5.3).
    pub(crate) alive: Arc<ServersAlive<Uuid>>,
    /// Whether the server is stopping (ADM-8.6).
    pub(crate) stopping: AtomicBool,
    /// The requests in course (ADM-8.6).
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
        }
    }

    /// Where the issuer is read from.
    pub(crate) fn issuer_source(&self) -> IssuerSource<'_> {
        IssuerSource {
            calls: self.calls.as_ref(),
            issuer: &self.values.identity.issuer,
            groups_from: self.values.identity.groups_from,
            clock: self.clock,
        }
    }

    /// Notes the start of a complete round of the feeds.
    pub(crate) fn round_completed(&self, started: MonotonicInstant) {
        if let Ok(mut complete) = self.complete_round.lock() {
            *complete = Some(started);
        }
    }

    /// The start of the last complete round, `None` before the first.
    pub(crate) fn last_complete_round(&self) -> Option<MonotonicInstant> {
        self.complete_round
            .lock()
            .ok()
            .and_then(|complete| *complete)
    }

    /// Whether the server is stopping (ADM-8.6).
    pub(crate) fn is_stopping(&self) -> bool {
        self.stopping.load(Ordering::SeqCst)
    }
}

/// The failure of a request that needs the feed after the server wrote "leaving":
/// `CYX_STO_UNAVAILABLE`, to be asked again of another server (STO-4.16).
pub(crate) fn feed_left() -> Failure {
    RetryAfterSeconds::new(UNAVAILABLE_WAIT).map_or_else(Failure::internal, |wait| {
        Failure::retry_after(RetryAfterErrorCode::STO_UNAVAILABLE, wait)
    })
}
