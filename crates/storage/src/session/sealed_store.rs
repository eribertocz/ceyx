//! A view of the store in which the steps of sealed sequences are plaintext: what is created
//! is sealed, what is read is opened (STO-7.6). The writing and reading of steps (STO-3) then
//! run unchanged over it.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use ceyx_clock_and_randomness::Randomness;
use ceyx_contracts::error::Failure;

use super::key::SessionKeys;
use super::seal::{LONGEST_SEALED_STEP, open_step, seal_step};
use crate::sequence::{SequenceName, StepNumber};
use crate::store::{
    CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture, StoreTelemetry, corrupt,
};

/// The last step this view sealed: its object name, its plaintext and its object.
struct Sealed {
    /// The object name.
    name: String,
    /// The plaintext.
    plaintext: Vec<u8>,
    /// The sealed object.
    object: Vec<u8>,
}

/// The store `inner` seen through `keys`, for one act. A step is sealed once: the same
/// plaintext sent again under the same name, after an unclear create (STO-3.8), is the same
/// object, never sealed again. A step that does not open is read as no bytes, which no step
/// is, and the view remembers it ([`SealedStore::met_unopened`]).
pub(super) struct SealedStore<'a> {
    /// The store.
    inner: &'a dyn ObjectStore,
    /// The keys of `keys.sessions`.
    keys: &'a SessionKeys,
    /// The randomness port, for the nonces.
    randomness: &'a dyn Randomness,
    /// The last step sealed.
    last_sealed: Mutex<Option<Sealed>>,
    /// Whether a step read did not open.
    unopened: AtomicBool,
}

impl<'a> SealedStore<'a> {
    /// The view of `inner` through `keys`, with nonces from `randomness`.
    pub(super) fn new(
        inner: &'a dyn ObjectStore,
        keys: &'a SessionKeys,
        randomness: &'a dyn Randomness,
    ) -> Self {
        Self {
            inner,
            keys,
            randomness,
            last_sealed: Mutex::new(None),
            unopened: AtomicBool::new(false),
        }
    }

    /// Whether a step read through this view did not open (STO-7.6).
    pub(super) fn met_unopened(&self) -> bool {
        self.unopened.load(Ordering::Relaxed)
    }

    /// The object of `plaintext` sealed as the step `name`: the one sealed before when it is
    /// the same name and plaintext.
    fn sealed(&self, name: &ObjectName, plaintext: Vec<u8>) -> Result<Vec<u8>, Failure> {
        let mut last = self.last_sealed.lock().map_err(|_| Failure::internal())?;
        if let Some(sealed) = last.as_ref()
            && sealed.name == name.as_str()
            && sealed.plaintext == plaintext
        {
            return Ok(sealed.object.clone());
        }
        let (sequence, number) = step_of(name).ok_or_else(Failure::internal)?;
        let object = seal_step(self.keys, self.randomness, &sequence, number, &plaintext)?;
        *last = Some(Sealed {
            name: name.as_str().to_owned(),
            plaintext,
            object: object.clone(),
        });
        Ok(object)
    }

    /// The plaintext of the object `name` read: no bytes, remembered, when it does not open.
    async fn opened(&self, name: &ObjectName) -> Result<ReadOutcome, Failure> {
        let (sequence, number) = step_of(name).ok_or_else(Failure::internal)?;
        let object = match self.inner.read(name, LONGEST_SEALED_STEP).await {
            Ok(ReadOutcome::Found(object)) => object,
            Ok(ReadOutcome::Absent) => return Ok(ReadOutcome::Absent),
            Err(failure) if failure == corrupt() => Vec::new(),
            Err(failure) => return Err(failure),
        };
        let plaintext = open_step(self.keys, &sequence, number, &object).unwrap_or_else(|_| {
            self.unopened.store(true, Ordering::Relaxed);
            Vec::new()
        });
        Ok(ReadOutcome::Found(plaintext))
    }
}

impl ObjectStore for SealedStore<'_> {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let object = self.sealed(name, body)?;
            self.inner.create(name, object).await
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, _: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(self.opened(name))
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        self.inner.list(prefix)
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.inner.delete(name)
    }
    fn telemetry(&self) -> Option<&StoreTelemetry> {
        self.inner.telemetry()
    }
}

/// The sequence and number of the step `name` names, from its name alone (STO-3.5, STO-7.6):
/// its sequence is the name without its last two segments.
fn step_of(name: &ObjectName) -> Option<(SequenceName, StepNumber)> {
    let (rest, _) = name.as_str().rsplit_once('/')?;
    let (sequence, _) = rest.rsplit_once('/')?;
    let sequence = SequenceName::new(sequence).ok()?;
    let number = sequence.step_number_of(name)?;
    Some((sequence, number))
}
