//! The tests of the server of `ceyx serve` (ADM-6.1, ADM-7.13, ADM-7.14, ADM-8.2, ADM-8.6),
//! against a store folder of the tests and a provider that answers what the tests give: no
//! test reaches the network beyond the loopback address it opens.

pub(super) mod accipiter;
mod application;
mod asker;
mod brand;
mod configuration_hash;
pub(super) mod door;
mod fail_closed;
mod feed_left;
mod folder_access;
mod issuer;
mod issuers;
pub(super) mod library;
mod library_events;
mod maintenance;
mod observability;
mod overload;
mod pki;
pub(super) mod read_only;
mod read_only_streams;
mod readiness;
mod renewal;
mod rounds;
mod stopping;
mod watched_store;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ceyx_accipiter_client::Accipiter;
use ceyx_clock_and_randomness::{Clock, ManualClock, Randomness};
use ceyx_configuration::{Configuration, Registry, SecretSource, read, read_secrets};
use ceyx_crypto::SystemRandomness;
use ceyx_http_server::CURRENT_VERSION;
use ceyx_sign_in::attempt::{ProviderCalls, ProviderFuture, ProviderReply, ProviderRequest};
use ceyx_storage::feed::{FeedWriter, Version};
use ceyx_storage::store::{
    FolderUse, GuardedStore, NamedStore, ObjectStore, StoreOpening, StoreProof,
};

use super::observability::Observability;
use super::proving::StorageProved;
use super::shared::Shared;
use super::{Lasting, StopSignal, WebServer, shared_state};

/// The configured issuer.
const ISSUER: &str = "https://issuer.example";

/// The key of `keys.sessions`: the bytes 0x20 to 0x3f.
const SESSION_KEY: &str = "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";

/// The key of `keys.signing`: an invented Ed25519 key in PKCS #8, as PEM.
const SIGNING_KEY: &str = "-----BEGIN PRIVATE KEY-----\n\
                           MC4CAQAwBQYDK2VwBCIEIAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8g\n\
                           -----END PRIVATE KEY-----\n";

/// A provider whose discovery document passes SGN-2.2 and whose key set is empty.
struct Provider;

impl ProviderCalls for Provider {
    fn call(&self, request: ProviderRequest) -> ProviderFuture<'_> {
        let body = if request.address.ends_with("/keys") {
            "{\"keys\":[]}".to_owned()
        } else {
            format!(
                "{{\"issuer\":\"{ISSUER}\",\"authorization_endpoint\":\"{ISSUER}/authorize\",\
                 \"token_endpoint\":\"{ISSUER}/token\",\"jwks_uri\":\"{ISSUER}/keys\"}}"
            )
        };
        Box::pin(async move {
            Ok(Ok(ProviderReply {
                status: 200,
                body: body.into_bytes(),
            }))
        })
    }
}

/// The provider of the tests, shared.
fn provider() -> Arc<dyn ProviderCalls> {
    Arc::new(Provider)
}

/// The secrets of the tests, in variables.
struct Secrets(BTreeMap<&'static str, &'static str>);

impl SecretSource for Secrets {
    fn read_file(&self, _path: &Path) -> Option<Vec<u8>> {
        None
    }

    fn read_variable(&self, name: &str) -> Option<String> {
        self.0.get(name).map(|value| (*value).to_owned())
    }
}

/// The secrets of [`configuration`].
fn secrets() -> Secrets {
    Secrets(BTreeMap::from([
        ("CLIENT_SECRET", "invented-secret"),
        ("SESSION_KEY", SESSION_KEY),
        ("SIGNING_KEY", SIGNING_KEY),
        ("TLS_CERTIFICATE", pki::CERTIFICATE),
        ("TLS_KEY", pki::KEY),
    ]))
}

/// The folder `name` of the tests, new and empty.
pub(super) fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir()
        .join(format!("ceyx-server-{}", std::process::id()))
        .join(name);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("store")).unwrap();
    folder
}

/// A port of the loopback address that is free now.
fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// The text of a configuration of 0.4.0 of the store in `folder`, listening on `port`.
pub(super) fn configuration_text(folder: &Path, port: u16) -> String {
    format!(
        "[storage]\nfolder = '{}'\n\n\
         [server]\naddress = \"https://ceyx.example\"\nlisten_port = {port}\n\
         drain = \"5s\"\n\
         tls_certificate = {{ env = \"TLS_CERTIFICATE\" }}\ntls_key = {{ env = \"TLS_KEY\" }}\n\n\
         [[identity.issuers]]\nid = \"people\"\nissuer = \"{ISSUER}\"\nclient_id = \"ceyx\"\n\
         client_secret = {{ env = \"CLIENT_SECRET\" }}\n\n\
         [keys]\nsessions = [{{ env = \"SESSION_KEY\" }}]\n\
         signing = [{{ env = \"SIGNING_KEY\" }}]\n\n\
         [accipiter]\naddress = \"https://accipiter.example\"\n",
        folder.join("store").display()
    )
}

/// Writes the configuration of `folder` listening on `port`, and gives its path.
fn configuration(folder: &Path, port: u16) -> PathBuf {
    let path = folder.join("ceyx.toml");
    std::fs::write(&path, configuration_text(folder, port)).unwrap();
    path
}

/// The store of a server of the tests, and what proves it again.
pub(super) type ProvedStore = (Arc<dyn ObjectStore>, Arc<dyn StoreProof>);

/// The store in `folder`, opened as a command does, and its proof on `clock`.
fn folder_store(folder: &Path, clock: &Arc<ManualClock>) -> ProvedStore {
    let mut opening = StoreOpening::new(
        NamedStore::Folder(folder.join("store")),
        Arc::clone(clock) as _,
        Arc::new(SystemRandomness),
        None,
    );
    opening.open_folder(FolderUse::Command).unwrap().unwrap();
    (opening.store().unwrap(), opening.running_proof().unwrap())
}

/// The server state `ceyx serve` builds for the configuration `text` of the store in `folder`,
/// as [`built_on`] builds it.
fn built(
    folder: &Path,
    text: &str,
    clock: &Arc<ManualClock>,
    randomness: &'static dyn Randomness,
    calls: Arc<dyn ProviderCalls>,
) -> (&'static Shared, Configuration) {
    built_on(folder_store(folder, clock), text, clock, randomness, calls)
}

/// The server state `ceyx serve` builds for the configuration `text` on the store `opened`,
/// its secrets those of [`secrets`], with the manual `clock`, `randomness` for the requests and
/// the provider `calls`; and the configuration.
fn built_on(
    store: ProvedStore,
    text: &str,
    clock: &Arc<ManualClock>,
    randomness: &'static dyn Randomness,
    calls: Arc<dyn ProviderCalls>,
) -> (&'static Shared, Configuration) {
    built_with(store, text, clock, randomness, (calls, accipiter::silent()))
}

/// As [`built_on`], with the provider and the Accipiter of `neighbors`.
fn built_with(
    (store, proof): ProvedStore,
    text: &str,
    clock: &Arc<ManualClock>,
    randomness: &'static dyn Randomness,
    (calls, accipiter): (Arc<dyn ProviderCalls>, Arc<dyn Accipiter>),
) -> (&'static Shared, Configuration) {
    let configuration = read(text, &Registry::installation_0_5_0()).unwrap();
    let secrets = read_secrets(&configuration, &secrets()).unwrap();
    let store: &'static GuardedStore = Box::leak(Box::new(GuardedStore::new(store)));
    let clock_port: Arc<dyn Clock> = Arc::clone(clock) as _;
    let static_clock: &'static dyn Clock = &**Box::leak(Box::new(Arc::clone(&clock_port)));
    let feed_randomness: &'static dyn Randomness = Box::leak(Box::new(SystemRandomness));
    let feed = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(FeedWriter::start(
            store,
            static_clock,
            feed_randomness,
            Version::from(CURRENT_VERSION),
        ))
        .unwrap();
    let door = WebServer {
        clock: clock_port,
        randomness: Arc::new(SystemRandomness),
        signal: Box::new(|| -> StopSignal { Box::pin(std::future::pending()) }),
        install_log: |_| {},
    };
    let lasting = Lasting {
        store,
        proof,
        calls,
        accipiter,
        clock: static_clock,
        randomness,
        feed,
        proved: StorageProved {
            at: clock.wall_time(),
            clock_offset: Duration::ZERO,
        },
    };
    let shared = shared_state(
        lasting,
        &configuration,
        &secrets,
        &door,
        &Observability::default(),
    )
    .unwrap();
    (shared, configuration)
}
