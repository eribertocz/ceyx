//! The users of the storage of a server (STO-12.1): each opened from its own configuration,
//! with its own `StoreOpening`, S3 client and server identity, and proved before any row
//! (STO-4.2, STO-4.5).

use std::sync::Arc;

use ceyx_clock_and_randomness::{Clock, Randomness, new_identifier};
use ceyx_configuration::{Registry, read};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::Uuid;
use ceyx_http_client::HttpClient;
use ceyx_storage::store::{FolderUse, ObjectStore, StoreOpening, named_store};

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

/// A user of the storage of a server, opened and proved.
pub(crate) struct Server {
    /// The store of the server, not delayed.
    pub(crate) store: Arc<dyn ObjectStore>,
    /// The identity of the server, for its step writer (STO-5.1).
    pub(crate) identity: Uuid,
}

/// Opens and proves the server of the configuration `text` with `ports`, its keys read through
/// `variable`: a folder first by its own step (STO-4.10), then the proof of STO-4.2 and, for an
/// S3-compatible store, the clock check of STO-4.5.
///
/// # Errors
///
/// The code of the configuration refused, `CYX_ADM_CONFIG_INVALID`, or of the failure of
/// opening, of the proof or of the clock check.
pub(crate) async fn open_server(
    text: &str,
    ports: &Ports,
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
    if let Some(opened) = opening.open_folder(FolderUse::Command) {
        opened?;
    }
    opening.prove(variable).await?;
    // A folder has no clock of its own to check.
    if let Some(checked) = opening.check_clock().await {
        checked?;
    }
    let store = opening.store().ok_or_else(Failure::internal)?;
    Ok(Server {
        store,
        identity: identity(ports)?,
    })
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
