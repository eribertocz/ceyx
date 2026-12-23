//! The ports a command reads the world through: the clock, the randomness, the variables of
//! the store, the calls to the identity provider and the server of `ceyx serve` (ENG-4.2,
//! STO-4.7, SGN-2.2, ADM-7.13).

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_configuration::{Configuration, Secrets};
use ceyx_contracts::error::Failure;
use ceyx_http_client::HttpClient;
use ceyx_http_server::ServerSettings;
use ceyx_sign_in::attempt::ProviderCalls;
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::store::{GuardedStore, StoreProof};
use tokio::net::TcpListener;

/// The ports of a command. The composition root gives the real ones (8.7); tests give
/// controlled ones, so that the same inputs print the same lines (ENG-4.1).
pub struct Ports<'lookup> {
    /// The clock port.
    pub clock: Arc<dyn Clock>,
    /// The randomness port.
    pub randomness: Arc<dyn Randomness>,
    /// The environment variable of a name, as the store reads its credentials (STO-4.7).
    pub variable: &'lookup dyn Fn(&str) -> Option<String>,
    /// The calls to the identity provider (SGN-2.2), made of the client of the command.
    pub identity_provider: ProviderDoor<'lookup>,
    /// The server `ceyx serve` hands its start to, or `None` when there is none: the step
    /// `server.listen` then fails as `CYX_INTERNAL`.
    pub server: Option<&'lookup dyn ServerDoor>,
}

/// Makes the calls to the identity provider of the client given, which trusts the authorities of
/// the configuration (REL-3.3). The composition root gives the client itself.
pub type ProviderDoor<'lookup> = &'lookup dyn Fn(HttpClient) -> Arc<dyn ProviderCalls>;

/// What `ceyx serve` hands to the server once `server.listen` opened its address
/// (ADM-7.13). The store, the clock and the randomness live as long as the process: every
/// request of the server holds them.
pub struct StartedServer {
    /// The configuration, `server.name` given the feed identity when the file leaves it out
    /// (CFG-2.15).
    pub configuration: Configuration,
    /// The secrets of the configuration.
    pub secrets: Secrets,
    /// The settings of the server: its address, origin, TLS and trusted proxies (ADM-8.3).
    pub settings: ServerSettings,
    /// The address of the configuration, opened.
    pub listener: TcpListener,
    /// The store, proved (STO-4.2), with the lock of its folder (STO-4.3), behind the mode of
    /// the server: every write, those of `feed` included, goes through it (ADM-6.6).
    pub store: &'static GuardedStore,
    /// What proves the store again while the server runs, past the mode (STO-4.2, STO-4.5).
    pub proof: Arc<dyn StoreProof>,
    /// The calls to the identity provider, with the authorities of the configuration trusted
    /// (SGN-2.2, REL-3.3).
    pub calls: Arc<dyn ProviderCalls>,
    /// The clock port.
    pub clock: &'static dyn Clock,
    /// The randomness port.
    pub randomness: &'static dyn Randomness,
    /// The feed of the server, its identity registered (STO-5.9).
    pub feed: FeedWriter<'static>,
    /// The difference of the clocks the step `storage.clock` measured (STO-4.5); zero on a local
    /// folder, which needs no such check.
    pub clock_offset: Duration,
}

/// The future of a server that serves: it ends once the server stopped as ADM-8.6 says.
pub type ServingFuture<'door> = Pin<Box<dyn Future<Output = ()> + 'door>>;

/// The server of `ceyx serve`, which the composition root gives (8.7): the doors and every
/// module the commands do not use.
pub trait ServerDoor: Sync {
    /// The server made of `started`, which serves when the future is polled, until the signal
    /// to stop (ADM-7.14).
    ///
    /// # Errors
    ///
    /// The failure of building the server; nothing is served.
    fn start(&self, started: StartedServer) -> Result<ServingFuture<'_>, Failure>;
}
