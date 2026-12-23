//! The servers of the measurement (STO-12.1): each opened from its own configuration, with its
//! own `StoreOpening`, S3 client, server identity, index of sessions and the delay of every
//! storage request, and proved before any row (STO-4.2, STO-4.5). They share the key of
//! `keys.sessions` of the run.

use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, Randomness, new_identifier, random_bytes};
use ceyx_configuration::{Registry, read};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::Uuid;
use ceyx_http_client::HttpClient;
use ceyx_index::session::SessionIndex;
use ceyx_sign_in::session::{ConfiguredIssuers, SessionLimits, Sessions};
use ceyx_storage::feed::{FeedWriter, Version};
use ceyx_storage::session::{SealedSteps, SessionKeys};
use ceyx_storage::store::{ObjectStore, StoreOpening, named_store};

use crate::delayed_store::DelayedStore;
use crate::installation::ISSUER;

/// The hexadecimal digits of the key, in order.
const DIGITS: &[u8; 16] = b"0123456789abcdef";

/// The ports of the run.
#[derive(Clone)]
pub(crate) struct Ports {
    /// The clock port.
    pub(crate) clock: Arc<dyn Clock>,
    /// The randomness port.
    pub(crate) randomness: Arc<dyn Randomness>,
}

/// Why a server could not be opened: the code of what failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OpeningFailed(pub(crate) String);

impl From<Failure> for OpeningFailed {
    fn from(failure: Failure) -> Self {
        Self(failure.code_text().to_owned())
    }
}

/// The times a session of the measurement lives: the longest the configuration allows
/// (CFG-3.10, CFG-3.11), so that no session of a case ends by time while it is measured.
const LIMITS: SessionLimits = SessionLimits {
    idle: Duration::from_hours(24),
    longest: Duration::from_hours(7 * 24),
    screen_longest: None,
};

/// The key of `keys.sessions` of the run: 64 lowercase hexadecimal digits of the randomness
/// port (SGN-4.12). It is held in memory only: never printed nor written.
pub(crate) struct RunKey(String);

impl RunKey {
    /// A new key from `ports`.
    ///
    /// # Errors
    ///
    /// The failure of the randomness.
    pub(crate) fn new(ports: &Ports) -> Result<Self, Failure> {
        let bytes = random_bytes::<32>(&*ports.randomness)?;
        let text = bytes
            .iter()
            .flat_map(|byte| [byte >> 4, byte & 0x0f])
            .map(|digit| char::from(DIGITS[usize::from(digit)]))
            .collect();
        Ok(Self(text))
    }
}

/// A server of the measurement.
pub(crate) struct Server {
    /// The store of the server, delayed and counted.
    pub(crate) store: Arc<DelayedStore>,
    /// The identity of the server, for its step writer (STO-5.1).
    pub(crate) identity: Uuid,
    /// The keys of `keys.sessions`.
    pub(crate) keys: SessionKeys,
    /// The index of sessions of the server.
    pub(crate) index: SessionIndex,
    /// The issuers configured.
    issuers: ConfiguredIssuers,
    /// The ports of the run.
    pub(crate) ports: Ports,
}

impl Server {
    /// The server over `store`, delayed and counted, with `ports` and `key`.
    ///
    /// # Errors
    ///
    /// The failure of the identifier or of the key.
    pub(crate) fn over(
        store: Arc<dyn ObjectStore>,
        ports: &Ports,
        key: &RunKey,
    ) -> Result<Self, Failure> {
        let delayed = DelayedStore::new(
            store,
            Arc::clone(&ports.clock),
            Arc::clone(&ports.randomness),
        );
        Ok(Self {
            store: Arc::new(delayed),
            identity: identity(ports)?,
            keys: SessionKeys::from_configured(&[key.0.as_bytes()])?,
            index: SessionIndex::new(),
            issuers: ConfiguredIssuers::new([ISSUER.to_owned()]),
            ports: ports.clone(),
        })
    }

    /// The sealed steps of the server (STO-7.6).
    pub(crate) fn steps(&self) -> SealedSteps<'_> {
        SealedSteps {
            store: &*self.store,
            keys: &self.keys,
            clock: &*self.ports.clock,
            randomness: &*self.ports.randomness,
            server: self.identity.clone(),
        }
    }

    /// The sessions of the server (SGN-4).
    pub(crate) fn sessions(&self) -> Sessions<'_> {
        Sessions {
            steps: self.steps(),
            index: &self.index,
            limits: LIMITS,
            issuers: &self.issuers,
        }
    }

    /// A feed of the server, started (STO-5.1).
    ///
    /// # Errors
    ///
    /// The failure of the start; [`Failure::internal`] for a version of this Ceyx that is not
    /// a version.
    pub(crate) async fn feed(&self) -> Result<FeedWriter<'_>, Failure> {
        let version = Version::parse(env!("CARGO_PKG_VERSION")).ok_or_else(Failure::internal)?;
        FeedWriter::start(
            &*self.store,
            &*self.ports.clock,
            &*self.ports.randomness,
            version,
        )
        .await
    }
}

/// Opens and proves the server of the configuration `text` with `ports` and `key`, its keys
/// of the store read through `variable`: the proof of STO-4.2, then the clock check of STO-4.5.
///
/// # Errors
///
/// The code of the configuration refused, `CYX_ADM_CONFIG_INVALID`, or of the failure of
/// opening, of the proof or of the clock check.
pub(crate) async fn open_server(
    text: &str,
    ports: &Ports,
    key: &RunKey,
    variable: &dyn Fn(&str) -> Option<String>,
) -> Result<Server, OpeningFailed> {
    let configuration = read(text, &Registry::installation())
        .map_err(|_| OpeningFailed(ErrorCode::ADM_CONFIG_INVALID.as_str().to_owned()))?;
    let named = named_store(&configuration)?;
    let http = HttpClient::new(Arc::clone(&ports.clock))?;
    let mut opening = StoreOpening::new(
        named,
        Arc::clone(&ports.clock),
        Arc::clone(&ports.randomness),
        Some(Arc::new(http)),
    );
    opening.prove(variable).await?;
    opening
        .check_clock()
        .await
        .ok_or_else(Failure::internal)??;
    let store = opening.store().ok_or_else(Failure::internal)?;
    Ok(Server::over(store, ports, key)?)
}

/// A new server identity from the ports.
///
/// # Errors
///
/// The failure of the identifier; [`Failure::internal`] for one that is not a `Uuid`.
fn identity(ports: &Ports) -> Result<Uuid, Failure> {
    let identifier = new_identifier(&*ports.clock, &*ports.randomness)?;
    Uuid::parse(&identifier.hyphenated().to_string()).ok_or_else(Failure::internal)
}

/// The prefix of the run, `load-<uuid>` (CFG-5.2): a new identifier, so every run starts on an
/// empty prefix.
///
/// # Errors
///
/// The failure of the identifier.
pub(crate) fn run_prefix(ports: &Ports) -> Result<String, Failure> {
    let identifier = new_identifier(&*ports.clock, &*ports.randomness)?;
    Ok(format!("load-{}", identifier.hyphenated()))
}
