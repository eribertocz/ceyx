//! The keys of Accipiter, kept and read again (RCT-2.2, SGN-2.2).

use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant, within};
use ceyx_contracts::error::RetryAfterSeconds;
use tokio::sync::{Mutex, RwLock};

use crate::ports::ReceiptKeys;
use crate::published_keys::{NotVerified, PublishedKeys};
use crate::receipt::SignedReceipt;
use crate::refusal::ReceiptRefusal;

/// The longest the keys are kept before they are read again (SGN-2.2).
const LONGEST_KEPT: Duration = Duration::from_hours(24);

/// The shortest time between two reads (RCT-2.2).
const PAUSE: Duration = Duration::from_secs(30);

/// The longest a read takes (PRF-4.8).
const LONGEST_READ: Duration = Duration::from_secs(5);

/// The last read of the keys.
#[derive(Clone, Copy)]
struct LastRead {
    /// When it started.
    at: MonotonicInstant,
    /// Whether it gave the keys.
    gave_keys: bool,
}

/// What is kept.
#[derive(Clone, Default)]
struct Kept {
    /// The keys, with the instant they were read at.
    keys: Option<(Arc<PublishedKeys>, MonotonicInstant)>,
    /// The last read.
    last: Option<LastRead>,
}

/// The keys of Accipiter, in memory, which every check of a server shares.
pub struct ReceiptKeyring {
    /// What reads them.
    port: Arc<dyn ReceiptKeys>,
    /// The clock port.
    clock: Arc<dyn Clock>,
    /// What is kept.
    kept: RwLock<Kept>,
    /// Held by the one read at a time.
    reading: Mutex<()>,
}

impl ReceiptKeyring {
    /// A keyring that reads the keys through `port` when the first receipt asks for them.
    #[must_use]
    pub fn new(port: Arc<dyn ReceiptKeys>, clock: Arc<dyn Clock>) -> Self {
        Self {
            port,
            clock,
            kept: RwLock::default(),
            reading: Mutex::default(),
        }
    }

    /// What the receipt `jws` says, once its signature and its key are verified (RCT-2.1).
    ///
    /// The keys are read again when they are 24 hours old and when none is the one the receipt
    /// names, never twice in 30 seconds. A kept key goes on verifying when they cannot be read.
    pub(crate) async fn verify(&self, jws: &str) -> Result<SignedReceipt, ReceiptRefusal> {
        let kept = self.kept.read().await.clone();
        let (keys, is_fresh) = match kept.keys {
            Some((keys, read_at)) => (keys, self.since(read_at) < LONGEST_KEPT),
            None => (Arc::default(), true),
        };
        match keys.verify(jws) {
            // Without keys, this is a text that no key would verify.
            Err(NotVerified::Invalid) if is_fresh => return Err(ReceiptRefusal::Invalid),
            Ok(receipt) if is_fresh => return Ok(receipt),
            _ => {}
        }
        let kept = self.read_again().await;
        let verified = match &kept.keys {
            Some((keys, _)) => keys.verify(jws),
            None => Err(NotVerified::UnknownKey),
        };
        verified.map_err(|refusal| match (refusal, kept.last) {
            (NotVerified::UnknownKey, Some(last)) if !last.gave_keys => {
                ReceiptRefusal::KeysUnavailable {
                    retry_after: self.wait_after(last),
                }
            }
            _ => ReceiptRefusal::Invalid,
        })
    }

    /// Reads the keys again, unless they were read less than 30 seconds ago, and gives what is kept
    /// then. Who comes during a read waits for it, and makes no other.
    async fn read_again(&self) -> Kept {
        let _one = self.reading.lock().await;
        let kept = self.kept.read().await.clone();
        if kept.last.is_some_and(|last| self.since(last.at) < PAUSE) {
            return kept;
        }
        let at = self.clock.monotonic();
        let read = within(self.clock.as_ref(), LONGEST_READ, self.port.fetch()).await;
        let keys = match read {
            Ok(Ok(document)) => PublishedKeys::read(&document),
            Ok(Err(_)) | Err(_) => None,
        };
        let mut now = self.kept.write().await;
        now.last = Some(LastRead {
            at,
            gave_keys: keys.is_some(),
        });
        if let Some(keys) = keys {
            now.keys = Some((Arc::new(keys), at));
        }
        now.clone()
    }

    /// The time since `instant`.
    fn since(&self, instant: MonotonicInstant) -> Duration {
        self.clock
            .monotonic()
            .duration_since(instant)
            .unwrap_or_default()
    }

    /// The seconds until the keys may be read again after `last`.
    fn wait_after(&self, last: LastRead) -> RetryAfterSeconds {
        let left = PAUSE.saturating_sub(self.since(last.at));
        let seconds = left.as_nanos().div_ceil(1_000_000_000);
        RetryAfterSeconds::at_least_one(u32::try_from(seconds).unwrap_or(u32::MAX))
    }
}
