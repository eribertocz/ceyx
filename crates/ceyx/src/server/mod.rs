//! The server of `ceyx serve` (ADM-7.13, ADM-7.14, ADM-8.6): what the commands hand over once
//! `server.listen` opened its address, made into the web door with every handler of 0.2.0, the
//! rounds of the feeds and the issuer and the renewal of the sessions' tokens, served until the
//! signal to stop, then stopped.

mod application;
mod client_key;
mod door;
#[cfg(test)]
mod embedding;
mod files;
mod handlers;
mod issuer;
mod renewing;
mod rounds;
mod settings;
mod shared;
mod stop;

#[cfg(test)]
mod tests;

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use ceyx_activity_log::record::Recorder;
use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_commands::{ServerDoor, ServingFuture, StartedServer};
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
use ceyx_telemetry::Metrics;
use ceyx_web_door::route_table;
use ceyx_web_door::sign_in::ProviderHolder;
use tokio::net::TcpListener;
use tokio::sync::{Mutex as AsyncMutex, RwLock};

use door::web_door;
use issuer::KnownIssuer;
use renewing::{RenewedSessions, keep_renewing};
use rounds::{follow_feeds, keep_issuer};
use settings::ServerValues;
use shared::Shared;

pub(crate) use stop::signal_to_stop;

/// The future of the signal to stop.
pub(crate) type StopSignal = Pin<Box<dyn Future<Output = ()> + Send>>;

/// The server the commands hand their start to (8.7).
pub(crate) struct WebServer {
    /// The clock port.
    pub(crate) clock: Arc<dyn Clock>,
    /// The randomness port.
    pub(crate) randomness: Arc<dyn Randomness>,
    /// The calls to the identity provider (SGN-2.2).
    pub(crate) calls: Arc<dyn ProviderCalls>,
    /// The signal to stop, made when the server starts to serve.
    pub(crate) signal: Box<dyn Fn() -> StopSignal + Sync>,
}

impl ServerDoor for WebServer {
    fn start(&self, started: StartedServer) -> Result<ServingFuture<'_>, Failure> {
        let StartedServer {
            configuration,
            secrets,
            settings,
            listener,
            store,
            clock,
            randomness,
            feed,
        } = started;
        let lasting = Lasting {
            store,
            clock,
            randomness,
            feed,
        };
        let values = ServerValues::read(&configuration, &secrets)?;
        let grants = RoleGrants::from_configuration(&configuration);
        let shared = shared_state(lasting, values, grants, self);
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
        Ok(Box::pin(serve(shared, server, listener, (self.signal)())))
    }
}

/// What the commands opened that lives as long as the process.
struct Lasting {
    /// The store.
    store: &'static dyn ceyx_storage::store::ObjectStore,
    /// The clock port.
    clock: &'static dyn Clock,
    /// The randomness port.
    randomness: &'static dyn Randomness,
    /// The feed, its identity registered.
    feed: ceyx_storage::feed::FeedWriter<'static>,
}

/// What the server shares, for the life of its process: `lasting`, the settings `values` and
/// the role grants `grants`, with the ports of `door` shared, the recorder of the activity log
/// and the metrics the server is built with.
fn shared_state(
    lasting: Lasting,
    values: ServerValues,
    grants: RoleGrants,
    door: &WebServer,
) -> &'static Shared {
    let metrics = Metrics::disabled();
    let server = lasting.feed.identity().clone();
    let steps = StepWriter {
        store: lasting.store,
        clock: lasting.clock,
        randomness: lasting.randomness,
        server: server.clone(),
    };
    let clock = Arc::clone(&door.clock);
    let streams = EventStreams::new(Arc::clone(&clock), values.lifetimes);
    let alive = Arc::new(ServersAlive::new(server.clone()));
    let shared = Shared {
        store: lasting.store,
        clock: lasting.clock,
        clock_port: Arc::clone(&clock),
        randomness: lasting.randomness,
        server,
        grants,
        calls: Arc::clone(&door.calls),
        provider: ProviderHolder::new(),
        issuer: KnownIssuer::default(),
        index: SessionIndex::new(),
        feed: RwLock::new(Some(AsyncMutex::new(lasting.feed))),
        memory: AsyncMutex::new(HeldSessions::new()),
        renewing: RenewedSessions::default(),
        seen: SeenLogoutTokens::new(),
        streams: Arc::new(streams),
        complete_round: Mutex::new(None),
        recorder: Recorder::new(steps, metrics.clone()),
        metrics,
        alive,
        stopping: AtomicBool::new(false),
        in_course: AtomicUsize::new(0),
        values,
    };
    Box::leak(Box::new(shared))
}

/// Serves `server` on `listener` with the rounds of `shared` until `signal`, then stops it
/// (ADM-8.6). From the signal on, the server answers "not ready" and accepts no connection.
async fn serve(
    shared: &'static Shared,
    server: Server,
    listener: TcpListener,
    signal: impl Future<Output = ()>,
) {
    tokio::spawn(follow_feeds(shared));
    tokio::spawn(keep_issuer(shared));
    tokio::spawn(keep_renewing(shared));
    server
        .serve(listener, async {
            signal.await;
            shared.stopping.store(true, Ordering::SeqCst);
        })
        .await;
    stop::stop(shared).await;
}
