//! The proof of the store of a running server (STO-4.2, STO-4.5): made again every hour, and
//! every minute while the server is read-only (ADM-6.6, STO-4.16) or while the last proof
//! decided nothing. A proof that fails makes the server read-only and one that passes ends the
//! mode, in the [`GuardedStore`] every read and write of the server goes through; the proof
//! itself goes through the store. Each change of mode goes at once to the event streams the
//! server holds (REL-6.4). Every wait is a sleep of the clock port (ENG-4.2).

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ceyx_clock_and_randomness::WallTime;
use ceyx_storage::store::{GuardedStore, Mode, StoreProof, StoreProved};

use super::shared::Shared;

/// How often a store is proved (STO-4.2).
const PROOF_EVERY: Duration = Duration::from_hours(1);

/// How often a store is proved while the server is read-only (STO-4.16).
const PROOF_AGAIN_EVERY: Duration = Duration::from_mins(1);

/// What Health shows of the proofs of storage (CON-67.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StorageProved {
    /// When the last proof that passed did.
    pub(crate) at: WallTime,
    /// The last difference of the clocks measured, also one too large (STO-4.5); zero on a
    /// local folder, which has no clock of its own.
    pub(crate) clock_offset: Duration,
}

/// The store of the server with its mode, how it is proved, and what the proofs found.
pub(crate) struct Proving {
    /// The store, guarded by the mode.
    guarded: &'static GuardedStore,
    /// The proof of the store.
    proof: Arc<dyn StoreProof>,
    /// What Health shows.
    last: Mutex<StorageProved>,
}

impl Proving {
    /// The proofs `proof` of the store of `guarded`, after the one of the start, `started`.
    pub(crate) fn new(
        guarded: &'static GuardedStore,
        proof: Arc<dyn StoreProof>,
        started: StorageProved,
    ) -> Self {
        Self {
            guarded,
            proof,
            last: Mutex::new(started),
        }
    }

    /// Whether the server is read-only (ADM-6.6).
    pub(crate) fn is_read_only(&self) -> bool {
        self.guarded.mode() != Mode::Writable
    }

    /// What Health shows of the proofs.
    pub(crate) fn last(&self) -> StorageProved {
        *self.last.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Proves the store once, at the wall time `now` gives when the proof ends.
    async fn prove(&self, now: impl Fn() -> WallTime) -> StoreProved {
        let proved = self.guarded.prove(&*self.proof).await;
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        if proved.outcome.is_ok() {
            last.at = now();
        }
        if let Some(offset) = proved.clock_offset {
            last.clock_offset = offset;
        }
        proved
    }
}

/// Proves the store of `shared` when it is due, until it is stopping (ADM-8.6). The proof of
/// the start was made just before. The code of a proof that fails goes to the log.
pub(crate) async fn keep_proving(shared: &'static Shared) {
    let mut wait = PROOF_EVERY;
    loop {
        shared.clock.sleep(wait).await;
        if shared.is_stopping() {
            return;
        }
        let proved = shared.proving.prove(|| shared.clock.wall_time()).await;
        // Only a broken lock fails here, and it ends every stream at its next change.
        let _told = shared
            .streams
            .read_only_changed(shared.proving.is_read_only());
        wait = match proved.outcome {
            Ok(()) => PROOF_EVERY,
            Err(failure) => {
                tracing::warn!(event = "store_proof_failed", code = failure.code_text());
                PROOF_AGAIN_EVERY
            }
        };
    }
}
