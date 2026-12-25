//! The read-only mode of a server (ADM-6.6, ADM-6.7, STO-11.3): a store that wraps the
//! server's store and refuses every write while the last proof of storage failed.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};

use super::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture, StoreTelemetry};

/// The wait of `CYX_STO_READ_ONLY`, in seconds: the store is proved again every minute
/// (STO-4.16).
const READ_ONLY_WAIT: u32 = 60;

/// What a proof of a running server's store found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StoreProved {
    /// Whether the store passed. A failure is `CYX_STO_NOT_SUPPORTED`, `CYX_STO_CLOCK_SKEW`,
    /// `CYX_STO_UNAVAILABLE` or `CYX_STO_CORRUPT`.
    pub outcome: Result<(), Failure>,
    /// The difference of the clocks, also when it is too large (STO-4.5); `None` when it was not
    /// measured: the proof failed before, or the store is a local folder.
    pub clock_offset: Option<Duration>,
}

impl StoreProved {
    /// A proof that ended with `outcome` and did not measure the clock.
    #[must_use]
    pub const fn undecided_clock(outcome: Result<(), Failure>) -> Self {
        Self {
            outcome,
            clock_offset: None,
        }
    }
}

/// The future of a proof.
pub type ProofFuture<'a> = Pin<Box<dyn Future<Output = StoreProved> + Send + 'a>>;

/// The proof of a running server's store: the proof of STO-4.2 and, where the store has one,
/// the clock check of STO-4.5. Its objects are written through the server's store itself, never
/// through a [`GuardedStore`], so a proof can pass in read-only mode.
pub trait StoreProof: Send + Sync {
    /// Proves the store.
    fn prove(&self) -> ProofFuture<'_>;
}

/// Why a server is read-only: the code of the proof that failed (ADM-6.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadOnlyReason {
    /// The store failed the proof, `CYX_STO_NOT_SUPPORTED` (STO-4.2).
    NotSupported,
    /// The clock differs from the store's, `CYX_STO_CLOCK_SKEW` (STO-4.5).
    ClockSkew,
}

impl ReadOnlyReason {
    /// The code of the failure that made the server read-only.
    #[must_use]
    pub const fn code(self) -> RetryAfterErrorCode {
        match self {
            Self::NotSupported => RetryAfterErrorCode::STO_NOT_SUPPORTED,
            Self::ClockSkew => RetryAfterErrorCode::STO_CLOCK_SKEW,
        }
    }

    /// The reason `failure` gives, when it is one that makes a server read-only.
    fn of(failure: &Failure) -> Option<Self> {
        [Self::NotSupported, Self::ClockSkew]
            .into_iter()
            .find(|reason| reason.code().as_str() == failure.code_text())
    }
}

/// The mode of a server's store (ADM-6.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Every operation reaches the store.
    Writable,
    /// Writes are refused with `CYX_STO_READ_ONLY`; reads reach the store.
    ReadOnly(ReadOnlyReason),
}

/// The server's store, guarded by its mode: `read` and `list` always reach it; `create` and
/// `delete` reach it only while writable (STO-11.3).
pub struct GuardedStore {
    /// The server's store.
    inner: Arc<dyn ObjectStore>,
    /// The mode, set by the last proof that decided it.
    mode: RwLock<Mode>,
}

impl GuardedStore {
    /// Guards `inner`, writable: the proof at start is the start's business (STO-4.2).
    #[must_use]
    pub fn new(inner: Arc<dyn ObjectStore>) -> Self {
        Self {
            inner,
            mode: RwLock::new(Mode::Writable),
        }
    }

    /// The current mode, for Health.
    #[must_use]
    pub fn mode(&self) -> Mode {
        *self.mode.read().unwrap_or_else(PoisonError::into_inner)
    }

    /// Runs `proof` and sets the mode from its answer (ADM-6.6): a pass makes the store
    /// writable; `CYX_STO_NOT_SUPPORTED` or `CYX_STO_CLOCK_SKEW` makes it read-only; any other
    /// failure, an unreachable store included (ADM-6.7), leaves the mode unchanged. What the
    /// proof found is answered as it is.
    pub async fn prove(&self, proof: &dyn StoreProof) -> StoreProved {
        let proved = proof.prove().await;
        let decided = match &proved.outcome {
            Ok(()) => Some(Mode::Writable),
            Err(failure) => ReadOnlyReason::of(failure).map(Mode::ReadOnly),
        };
        if let Some(mode) = decided {
            *self.mode.write().unwrap_or_else(PoisonError::into_inner) = mode;
        }
        proved
    }

    /// `CYX_STO_READ_ONLY` when the store is read-only.
    fn refusal(&self) -> Option<Failure> {
        match self.mode() {
            Mode::Writable => None,
            Mode::ReadOnly(_) => Some(read_only()),
        }
    }
}

/// `CYX_STO_READ_ONLY`: a write on a server in read-only mode (STO-11.3, STO-4.16).
fn read_only() -> Failure {
    RetryAfterSeconds::new(READ_ONLY_WAIT).map_or_else(Failure::internal, |wait| {
        Failure::retry_after(RetryAfterErrorCode::STO_READ_ONLY, wait)
    })
}

/// Whether `failure` is `CYX_STO_READ_ONLY`: a write refused by the mode, which reached no store
/// and is no failure of it (ADM-6.6).
#[must_use]
pub fn is_read_only(failure: &Failure) -> bool {
    failure.code_text() == RetryAfterErrorCode::STO_READ_ONLY.as_str()
}

impl ObjectStore for GuardedStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        match self.refusal() {
            None => self.inner.create(name, body),
            Some(failure) => Box::pin(async move { Err(failure) }),
        }
    }

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        self.inner.read(name, maximum_bytes)
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        self.inner.list(prefix)
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        match self.refusal() {
            None => self.inner.delete(name),
            Some(failure) => Box::pin(async move { Err(failure) }),
        }
    }
    fn telemetry(&self) -> Option<&StoreTelemetry> {
        self.inner.telemetry()
    }
}
