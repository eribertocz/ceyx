//! Where the times are measured: the store beside the server, and the server on it (PRF-8.4).
//! The store is the S3-compatible one of the environment, as in the job `records`; without one,
//! a new folder of this machine, so that anybody can repeat the records (PRF-8.2).

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant};
use ceyx_contracts::error::Failure;
use ceyx_http_client::HttpClient;
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::installation::browser::Browser;
use crate::installation::configuration;
use crate::installation::process::{ServerProcess, free_port, write_configuration};
use crate::memory_store::MemoryStore;
use crate::people::{TEAMS, team};

/// The most objects copied at once.
const COPIED_AT_ONCE: usize = 64;

/// The sends of an object at most, after answers that are not clear (STO-3.8).
const MOST_SENDS: usize = 3;

/// The objects a copy leaves out, as a restored archive does (STO-11.16): the feeds of the
/// server that wrote the data, which is gone.
const LEFT_OUT: [&str; 2] = ["feeds/", "registry/"];

/// How often a server that starts is asked whether it is ready.
const ASKED_EVERY: Duration = Duration::from_millis(5);

/// How long a start is waited for: the longest bound of a start (STO-12.7).
const LONGEST_START: Duration = Duration::from_mins(10);

/// A server that runs, and the browser at it.
pub(crate) struct Served {
    /// The process, killed when it is dropped.
    _process: ServerProcess,
    /// The browser.
    pub(crate) browser: Browser,
    /// The time from its start until it was ready.
    pub(crate) ready_after: Duration,
}

/// A place for one installation.
pub(crate) struct Site {
    /// The folder of its files.
    folder: PathBuf,
    /// The table `storage` of its configuration.
    storage: String,
    /// The clock.
    clock: Arc<dyn Clock>,
}

impl Site {
    /// The installation whose files are in `folder`, new, and whose store is `storage`.
    ///
    /// # Errors
    ///
    /// The error of the operating system.
    pub(crate) fn new(
        folder: PathBuf,
        storage: String,
        clock: Arc<dyn Clock>,
    ) -> std::io::Result<Self> {
        std::fs::create_dir_all(&folder)?;
        Ok(Self {
            folder,
            storage,
            clock,
        })
    }

    /// The time since `start`.
    pub(crate) fn since(&self, start: MonotonicInstant) -> Duration {
        self.clock
            .monotonic()
            .duration_since(start)
            .unwrap_or_default()
    }

    /// The instant now.
    pub(crate) fn now(&self) -> MonotonicInstant {
        self.clock.monotonic()
    }

    /// Waits `time`.
    pub(crate) async fn wait(&self, time: Duration) {
        self.clock.sleep(time).await;
    }

    /// Starts a server on the store and waits until it is ready.
    ///
    /// # Errors
    ///
    /// Why it did not become ready.
    pub(crate) async fn serve(&self) -> Result<Served, String> {
        let told = |error: std::io::Error| error.to_string();
        let port = free_port().map_err(told)?;
        let teams: Vec<String> = (0..TEAMS).map(team).collect();
        let text = configuration::text(&self.storage, port, &teams);
        let path = write_configuration(&self.folder, "ceyx.toml", &text).map_err(told)?;
        let http = HttpClient::new(Arc::clone(&self.clock)).map_err(|_| "no client of HTTP")?;
        let browser = Browser::new(http, port);
        let log = self.folder.join("server.log");
        let start = self.now();
        let mut process = ServerProcess::start(&path, &log).map_err(told)?;
        loop {
            let answer = browser.open("/readyz").await;
            if answer.is_ok_and(|answer| answer.is_done()) {
                return Ok(Served {
                    _process: process,
                    browser,
                    ready_after: self.since(start),
                });
            }
            if !process.is_running() || self.since(start) > LONGEST_START {
                return Err(format!("no server is ready; see {}", log.display()));
            }
            self.wait(ASKED_EVERY).await;
        }
    }
}

/// Creates the object `name` holding `bytes` in `store`.
async fn create(store: &dyn ObjectStore, name: &str, bytes: Vec<u8>) -> Result<(), Failure> {
    let name = ObjectName::new(name)?;
    for _ in 0..MOST_SENDS {
        if store.create(&name, bytes.clone()).await? != CreateOutcome::Unclear {
            return Ok(());
        }
    }
    Err(Failure::internal())
}

/// Copies what `written` holds to `store`, many objects at once.
///
/// # Errors
///
/// The failure of the store.
pub(crate) async fn copy(
    written: &MemoryStore,
    store: &Arc<dyn ObjectStore>,
) -> Result<(), Failure> {
    let room = Arc::new(Semaphore::new(COPIED_AT_ONCE));
    let mut copies = JoinSet::new();
    for (name, bytes) in written.take()? {
        if LEFT_OUT.iter().any(|left| name.starts_with(left)) {
            continue;
        }
        let place = Arc::clone(&room).acquire_owned().await;
        let place = place.map_err(|_| Failure::internal())?;
        let store = Arc::clone(store);
        copies.spawn(async move {
            let _place = place;
            create(&*store, &name, bytes).await
        });
        while let Some(copied) = copies.try_join_next() {
            copied.map_err(|_| Failure::internal())??;
        }
    }
    while let Some(copied) = copies.join_next().await {
        copied.map_err(|_| Failure::internal())??;
    }
    Ok(())
}
