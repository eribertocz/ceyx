//! The server of `ceyx serve` (ADM-7.13, ADM-7.14, ADM-8.6): what the commands hand over once
//! `server.listen` opened its address, made into the web door with every handler of this
//! version, the index and the rounds of the feeds, the turns of Maintenance, the proofs of the store,
//! the issuers, the renewal of the sessions' tokens and what Viewing does by itself, served until the signal to stop, then stopped.

mod application;
mod asker;
mod client_key;
mod configuration_hash;
mod door;
#[cfg(test)]
mod embedding;
mod fail_closed;
mod files;
mod folder_access;
mod following;
mod gauges;
mod handlers;
mod health;
mod index_start;
mod issuer;
mod left_feed;
mod library_events;
mod library_routes;
mod library_state;
mod observability;
mod overload;
mod proving;
mod renewing;
mod rounds;
mod settings;
mod shared;
mod sign_of_life;
mod stop;
mod turns;
mod viewing;
mod watched_store;

#[cfg(test)]
mod tests;

use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

use ceyx_accipiter_client::Accipiter;
use ceyx_activity_log::record::Recorder;
use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_commands::{ServerDoor, ServingFuture, StartedServer};
use ceyx_configuration::{Configuration, Secrets};
use ceyx_contracts::error::Failure;
use ceyx_events::EventStreams;
use ceyx_http_server::{Server, ServerParts, ServerSettings};
use ceyx_index::session::SessionIndex;
use ceyx_limits::ServersAlive;
use ceyx_roles::RoleGrants;
use ceyx_sign_in::attempt::ProviderCalls;
use ceyx_sign_in::sign_out::SeenLogoutTokens;
use ceyx_storage::sequence::StepWriter;
use ceyx_storage::session::HeldSessions;
use ceyx_storage::store::{GuardedStore, ObjectStore, StoreProof};
use ceyx_telemetry::LogLines;
use ceyx_web_door::route_table;
use tokio::net::TcpListener;
use tokio::sync::{Mutex as AsyncMutex, RwLock, watch};
use tokio::task::JoinSet;

use door::{CountedDoor, web_door};
use index_start::store_bundles;
use issuer::KnownIssuers;
use library_state::LibraryState;
use observability::Observability;
use overload::{forget_idle_people, person_queues, server_load};
use proving::{Proving, StorageProved, keep_proving};
use renewing::{RenewedSessions, keep_renewing};
use rounds::{follow_feeds, keep_issuers};
use settings::ServerValues;
use shared::Shared;
use stop::Running;
use turns::take_turns;
use viewing::{ViewingState, accipiter_of, keep_viewing, serve_viewing};
use watched_store::WatchedStore;

pub(crate) use stop::signal_to_stop;

/// The future of the signal to stop.
pub(crate) type StopSignal = Pin<Box<dyn Future<Output = ()> + Send>>;

/// The server the commands hand their start to (8.7).
pub(crate) struct WebServer {
    /// The clock port.
    pub(crate) clock: Arc<dyn Clock>,
    /// The randomness port.
    pub(crate) randomness: Arc<dyn Randomness>,
    /// The signal to stop, made when the server starts to serve.
    pub(crate) signal: Box<dyn Fn() -> StopSignal + Sync>,
    /// Makes the subscriber given the one of the process, which writes the technical log.
    pub(crate) install_log: fn(LogLines),
}

impl ServerDoor for WebServer {
    fn start(&self, started: StartedServer) -> Result<ServingFuture<'_>, Failure> {
        let StartedServer {
            configuration,
            secrets,
            settings,
            listener,
            store,
            proof,
            calls,
            clock,
            randomness,
            feed,
            clock_offset,
        } = started;
        let accipiter = accipiter_of(&configuration, &secrets, &self.clock, &self.randomness)?;
        let lasting = Lasting {
            store,
            proof,
            calls,
            accipiter,
            clock,
            randomness,
            feed,
            proved: StorageProved {
                at: clock.wall_time(),
                clock_offset,
            },
        };
        let (observability, lines) =
            Observability::open(&configuration, &secrets, &self.clock, &self.randomness)?;
        (self.install_log)(lines);
        let shared = shared_state(lasting, &configuration, &secrets, self, &observability)?;
        let door = web_door(shared, &configuration)?
            .with_activity(&secrets)?
            .with_key_set(&secrets)?;
        let server = self.server_of(settings, door, (shared, &observability))?;
        Ok(Box::pin(serve(
            shared,
            server,
            listener,
            (self.signal)(),
            observability,
        )))
    }
}

impl WebServer {
    /// The HTTP server of `settings` whose requests `door` answers, with the metrics of `shared` and the
    /// tracer of `observability`.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when the table of routes is not one.
    fn server_of(
        &self,
        settings: ServerSettings,
        door: CountedDoor,
        (shared, observability): (&Shared, &Observability),
    ) -> Result<Server, Failure> {
        let parts = ServerParts {
            table: route_table()?,
            handler: Arc::new(door),
            clock: Arc::clone(&self.clock),
            randomness: Arc::clone(&self.randomness),
            metrics: shared.metrics.clone(),
            tracer: observability.tracer(),
        };
        Ok(Server::new(settings, parts))
    }
}

/// What the commands opened that lives as long as the process.
struct Lasting {
    /// The store, guarded by the mode of the server (ADM-6.6).
    store: &'static GuardedStore,
    /// The proof of the store, for the life of the server (STO-4.2).
    proof: Arc<dyn StoreProof>,
    /// The calls to the identity provider (SGN-2.2).
    calls: Arc<dyn ProviderCalls>,
    /// The calls to Accipiter (CFG-4.1).
    accipiter: Arc<dyn Accipiter>,
    /// The clock port.
    clock: &'static dyn Clock,
    /// The randomness port.
    randomness: &'static dyn Randomness,
    /// The feed, its identity registered.
    feed: ceyx_storage::feed::FeedWriter<'static>,
    /// What the proof of the start found (STO-4.2).
    proved: StorageProved,
}

/// What the server shares, for the life of its process: `lasting`, the settings of
/// `configuration` and `secrets`, with the ports of `door` shared, and the recorder of the activity
/// log. The server counts in the metrics of `observability`, which reads its gauges, and
/// its store with it from now on.
///
/// # Errors
///
/// `CYX_INTERNAL` when a key the registry of 0.4.0 requires or gives a default is missing, or a
/// secret is not of its form, which the configuration refuses before a server starts.
fn shared_state(
    lasting: Lasting,
    configuration: &Configuration,
    secrets: &Secrets,
    door: &WebServer,
    observability: &Observability,
) -> Result<&'static Shared, Failure> {
    let values = ServerValues::read(configuration, secrets)?;
    let metrics = observability.metrics();
    if let Some(telemetry) = lasting.store.telemetry() {
        telemetry.install(Arc::clone(&door.clock), metrics.clone());
    }
    let server = lasting.feed.identity().clone();
    let store: &'static WatchedStore =
        Box::leak(Box::new(WatchedStore::new(lasting.store, lasting.clock)));
    let writer = || StepWriter {
        store,
        clock: lasting.clock,
        randomness: lasting.randomness,
        server: server.clone(),
    };
    let library = LibraryState::read(configuration, secrets, writer())?;
    let recorder = Recorder::new(writer(), metrics.clone());
    let clock = Arc::clone(&door.clock);
    let streams = EventStreams::new(Arc::clone(&clock), values.lifetimes);
    let alive = Arc::new(ServersAlive::new(server.clone()));
    let shared = Shared {
        store,
        proving: Proving::new(lasting.store, lasting.proof, lasting.proved),
        clock: lasting.clock,
        clock_port: Arc::clone(&clock),
        randomness: lasting.randomness,
        server,
        grants: RoleGrants::from_configuration(configuration),
        calls: lasting.calls,
        issuers: KnownIssuers::new(values.entries.len()),
        index: SessionIndex::new(),
        feed: RwLock::new(Some(Box::leak(Box::new(AsyncMutex::new(lasting.feed))))),
        memory: AsyncMutex::new(HeldSessions::new()),
        renewing: RenewedSessions::default(),
        seen: SeenLogoutTokens::new(),
        streams: Arc::new(streams),
        library,
        recorder,
        load: server_load(values.maximums, &metrics),
        queues: Arc::new(person_queues(&clock, &alive, &metrics)),
        viewing: ViewingState::read(configuration, lasting.accipiter, (&alive, &clock))?,
        metrics,
        alive,
        stopping: watch::Sender::new(false),
        in_course: AtomicUsize::new(0),
        values,
    };
    let shared: &'static Shared = Box::leak(Box::new(shared));
    serve_viewing(shared, &door.randomness);
    observability.read_gauges(|metrics| gauges::record_gauges(shared, metrics));
    Ok(shared)
}

/// Serves `server` on `listener` with the rounds of `shared` until `signal`, then stops it
/// (ADM-8.6). The files of its browser application are stored first, so that no server alive
/// ever meets a version whose files it cannot serve (STO-11.7, CON-59.3); when they cannot be,
/// the rounds try again before the server is ready. The signal is waited for from the start,
/// so that a store that does not answer never delays it. From it on, the server answers
/// "not ready" and accepts no connection.
async fn serve(
    shared: &'static Shared,
    server: Server,
    listener: TcpListener,
    signal: impl Future<Output = ()>,
    observability: Observability,
) {
    let mut signal = pin!(async {
        signal.await;
        shared.begin_stopping();
    });
    let is_stored = tokio::select! {
        biased;
        () = &mut signal => {
            return stop::stop(shared, &observability, Running::default()).await;
        }
        stored = store_bundles(shared) => stored.is_ok(),
    };
    let mut works = JoinSet::new();
    works.spawn(follow_feeds(shared, is_stored));
    works.spawn(take_turns(shared));
    works.spawn(keep_proving(shared));
    works.spawn(keep_issuers(shared));
    works.spawn(keep_renewing(shared));
    works.spawn(forget_idle_people(shared));
    works.spawn(keep_viewing(shared));
    let connections = server.serve(listener, signal).await;
    let running = Running { connections, works };
    stop::stop(shared, &observability, running).await;
}
