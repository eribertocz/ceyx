//! The server of `ceyx serve` (ADM-7.13, ADM-7.14, ADM-8.6): what the commands hand over once
//! `server.listen` opened its address, made into the web door with every handler of 0.3.0, the
//! index and the rounds of the feeds, the turns of Maintenance, the proofs of the store, the
//! issuer and the renewal of the sessions' tokens, served until the signal to stop, then stopped.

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
mod handlers;
mod health;
mod index_start;
mod issuer;
mod left_feed;
mod library_events;
mod library_routes;
mod library_state;
mod proving;
mod renewing;
mod rounds;
mod settings;
mod shared;
mod sign_of_life;
mod stop;
mod technical_log;
mod turns;
mod watched_store;

#[cfg(test)]
mod tests;

use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use ceyx_activity_log::record::Recorder;
use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_commands::{ServerDoor, ServingFuture, StartedServer};
use ceyx_configuration::{Configuration, Secrets};
use ceyx_contracts::error::Failure;
use ceyx_events::EventStreams;
use ceyx_http_server::{Server, ServerParts};
use ceyx_index::session::SessionIndex;
use ceyx_limits::ServersAlive;
use ceyx_roles::RoleGrants;
use ceyx_sign_in::attempt::ProviderCalls;
use ceyx_sign_in::sign_out::SeenLogoutTokens;
use ceyx_storage::sequence::StepWriter;
use ceyx_storage::session::HeldSessions;
use ceyx_storage::store::{GuardedStore, StoreProof};
use ceyx_telemetry::{LogLines, Metrics};
use ceyx_web_door::route_table;
use ceyx_web_door::sign_in::ProviderHolder;
use tokio::net::TcpListener;
use tokio::sync::{Mutex as AsyncMutex, RwLock};

use door::web_door;
use index_start::store_bundles;
use issuer::KnownIssuer;
use library_state::LibraryState;
use proving::{Proving, StorageProved, keep_proving};
use renewing::{RenewedSessions, keep_renewing};
use rounds::{follow_feeds, keep_issuer};
use settings::ServerValues;
use shared::Shared;
use technical_log::TechnicalLog;
use turns::take_turns;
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
        let lasting = Lasting {
            store,
            proof,
            calls,
            clock,
            randomness,
            feed,
            proved: StorageProved {
                at: clock.wall_time(),
                clock_offset,
            },
        };
        let (log, lines) =
            TechnicalLog::open(&configuration, &secrets, &self.clock, &self.randomness)?;
        (self.install_log)(lines);
        let shared = shared_state(lasting, &configuration, &secrets, self)?;
        let door = web_door(shared, &configuration)?
            .with_activity(&secrets)?
            .with_key_set(&secrets)?;
        let server = Server::new(
            settings,
            ServerParts {
                table: route_table()?,
                handler: Arc::new(door),
                clock: Arc::clone(&self.clock),
                randomness: Arc::clone(&self.randomness),
                metrics: shared.metrics.clone(),
            },
        );
        Ok(Box::pin(serve(
            shared,
            server,
            listener,
            (self.signal)(),
            log,
        )))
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
/// `configuration` and `secrets`, with the ports of `door` shared, the recorder of the activity
/// log and the metrics the server is built with.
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
) -> Result<&'static Shared, Failure> {
    let values = ServerValues::read(configuration, secrets)?;
    let metrics = Metrics::disabled();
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
        provider: ProviderHolder::new(),
        issuer: KnownIssuer::default(),
        index: SessionIndex::new(),
        feed: RwLock::new(Some(Box::leak(Box::new(AsyncMutex::new(lasting.feed))))),
        memory: AsyncMutex::new(HeldSessions::new()),
        renewing: RenewedSessions::default(),
        seen: SeenLogoutTokens::new(),
        streams: Arc::new(streams),
        library,
        recorder,
        metrics,
        alive,
        stopping: AtomicBool::new(false),
        in_course: AtomicUsize::new(0),
        values,
    };
    Ok(Box::leak(Box::new(shared)))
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
    log: TechnicalLog,
) {
    let mut signal = pin!(async {
        signal.await;
        shared.stopping.store(true, Ordering::SeqCst);
    });
    let is_stored = tokio::select! {
        biased;
        () = &mut signal => return stop::stop(shared, &log).await,
        stored = store_bundles(shared) => stored.is_ok(),
    };
    tokio::spawn(follow_feeds(shared, is_stored));
    tokio::spawn(take_turns(shared));
    tokio::spawn(keep_proving(shared));
    tokio::spawn(keep_issuer(shared));
    tokio::spawn(keep_renewing(shared));
    server.serve(listener, signal).await;
    stop::stop(shared, &log).await;
}
