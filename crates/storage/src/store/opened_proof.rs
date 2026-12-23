//! The proof of the store of a running server (STO-4.2, STO-4.5): the proof common to every
//! store, then, on object storage, the clock of the store.

use std::sync::Arc;

use ceyx_clock_and_randomness::{Clock, Randomness};

use super::proof::prove_store;
use super::read_only::{ProofFuture, StoreProof, StoreProved};
use super::s3_clock::within_limit;
use super::store_opening::Opened;

/// The proof of a store a [`StoreOpening`](super::StoreOpening) opened, made through that store
/// itself.
pub(super) struct OpenedProof {
    /// The store.
    pub(super) opened: Opened,
    /// The clock port.
    pub(super) clock: Arc<dyn Clock>,
    /// The randomness port.
    pub(super) randomness: Arc<dyn Randomness>,
}

impl OpenedProof {
    /// The proof, then the clock of the store: measured only once the proof passed.
    async fn run(&self) -> StoreProved {
        let store = self.opened.store();
        if let Err(failure) = prove_store(&*store, &*self.clock, &*self.randomness).await {
            return StoreProved::undecided_clock(Err(failure));
        }
        let Opened::ObjectStorage(store) = &self.opened else {
            return StoreProved::undecided_clock(Ok(()));
        };
        match store.measure_clock().await {
            Ok(offset) => StoreProved {
                outcome: within_limit(offset).map(|_| ()),
                clock_offset: Some(offset),
            },
            Err(failure) => StoreProved::undecided_clock(Err(failure)),
        }
    }
}

impl StoreProof for OpenedProof {
    fn prove(&self) -> ProofFuture<'_> {
        Box::pin(self.run())
    }
}
