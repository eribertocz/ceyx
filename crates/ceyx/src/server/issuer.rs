//! The issuers of people as this server knows them apart from the attempts of sign-in, each by
//! itself, so that the failure of one changes nothing for the others (REL-5.1): its
//! discovery document and its keys, read at start and refreshed at least every 24 hours
//! (SGN-2.2). "Ready" needs those of one issuer loaded (ADM-6.1, REL-5.7); sign-out names its sign-out endpoint
//! (CON-45.6) and back-channel sign-out checks a logout token with its keys (SGN-7.2).

use std::sync::atomic::{AtomicBool, Ordering};

use ceyx_clock_and_randomness::{Clock, WallTime};
use ceyx_contracts::error::Failure;
use ceyx_sign_in::attempt::{GroupsSource, ProviderCalls, ProviderKeys, ProviderMetadata};
use tokio::sync::Mutex;

/// The discovery document and the keys, read together.
pub(crate) struct IssuerRead {
    /// The discovery document, checked.
    pub(crate) metadata: ProviderMetadata,
    /// The signing keys.
    pub(crate) keys: ProviderKeys,
}

/// What this server knows of each issuer entry, in the order of the configuration (REL-5.1).
pub(crate) struct KnownIssuers(Vec<KnownIssuer>);

impl KnownIssuers {
    /// Nothing known yet of `count` entries.
    pub(crate) fn new(count: usize) -> Self {
        Self((0..count).map(|_| KnownIssuer::default()).collect())
    }

    /// What is known of the entry `index`, or `None` when there is no such entry.
    pub(crate) fn of(&self, index: usize) -> Option<&KnownIssuer> {
        self.0.get(index)
    }

    /// What is known of each entry, in their order.
    pub(crate) fn iter(&self) -> impl Iterator<Item = &KnownIssuer> {
        self.0.iter()
    }

    /// Whether the keys of one entry at least are loaded (REL-5.7, ADM-6.1).
    pub(crate) fn is_loaded(&self) -> bool {
        self.0.iter().any(KnownIssuer::is_loaded)
    }
}

/// One issuer this server knows: nothing until a read passed.
#[derive(Default)]
pub(crate) struct KnownIssuer {
    /// The last read that passed.
    read: Mutex<Option<IssuerRead>>,
    /// Whether a read passed.
    loaded: AtomicBool,
    /// Whether the last read passed and when it was made, `None` before the first (CON-67.5).
    last_read: std::sync::Mutex<Option<(bool, WallTime)>>,
}

/// Where the issuer is read from.
pub(crate) struct IssuerSource<'a> {
    /// The calls to the provider.
    pub(crate) calls: &'a dyn ProviderCalls,
    /// The configured issuer.
    pub(crate) issuer: &'a str,
    /// Where the groups are read (SGN-2.4).
    pub(crate) groups_from: GroupsSource,
    /// The clock port.
    pub(crate) clock: &'a dyn Clock,
}

impl KnownIssuer {
    /// Reads the discovery document and the keys again when none is held or the keys held must
    /// be refreshed (SGN-2.2); a read that fails keeps what is held.
    ///
    /// # Errors
    ///
    /// The failure of the read, when nothing is held after it.
    pub(crate) async fn refresh(&self, source: &IssuerSource<'_>) -> Result<(), Failure> {
        let mut read = self.read.lock().await;
        let due = read
            .as_ref()
            .is_none_or(|held| held.keys.must_refresh(source.clock.monotonic()));
        if !due {
            return Ok(());
        }
        let outcome = ProviderKeys::read_provider(
            source.calls,
            source.issuer,
            source.groups_from,
            source.clock,
        )
        .await;
        if let Ok(mut last) = self.last_read.lock() {
            *last = Some((outcome.is_ok(), source.clock.wall_time()));
        }
        match outcome {
            Ok((metadata, keys)) => {
                *read = Some(IssuerRead { metadata, keys });
                self.loaded.store(true, Ordering::SeqCst);
                Ok(())
            }
            Err(unread) if read.is_none() => Err(unread.failure()),
            Err(_) => Ok(()),
        }
    }

    /// Whether the keys are loaded (ADM-6.1).
    pub(crate) fn is_loaded(&self) -> bool {
        self.loaded.load(Ordering::SeqCst)
    }

    /// Whether the last read of the discovery document and the keys reached the provider, and
    /// when it was made; `None` before the first (CON-67.5).
    pub(crate) fn last_read(&self) -> Option<(bool, WallTime)> {
        self.last_read.lock().ok().and_then(|last| *last)
    }

    /// The discovery document as last read, or `None` when no read passed (CON-45.6).
    pub(crate) async fn metadata(&self) -> Option<ProviderMetadata> {
        self.read
            .lock()
            .await
            .as_ref()
            .map(|held| held.metadata.clone())
    }

    /// What is held, locked, for a check that needs the keys.
    pub(crate) async fn held(&self) -> tokio::sync::MutexGuard<'_, Option<IssuerRead>> {
        self.read.lock().await
    }
}
