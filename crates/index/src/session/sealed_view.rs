//! The store as the follower sees it: the steps of sealed sequences opened when read and sealed
//! when created (STO-7.6), so that an announcement of a session step is settled by reading its
//! step through the seal, never by reading its sealed bytes as a plain step (STO-5.8).

use std::sync::Mutex;

use ceyx_clock_and_randomness::Randomness;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_storage::sequence::{SequenceName, StepNumber};
use ceyx_storage::session::{LONGEST_SEALED_STEP, SessionKeys, is_sealed, open_step, seal_step};
use ceyx_storage::store::{
    CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture, StoreTelemetry,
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

/// The store `inner` seen through `keys` (STO-7.6): an object of a step of a sealed sequence is
/// read as its plaintext and created sealed under the first key; every other object passes
/// unchanged. A step sealed once is not sealed again: the same plaintext created again under
/// the same name, after an unclear create (STO-3.8), is the same object. A sealed step that does
/// not open is read as damaged (`CYX_STO_CORRUPT`), and read again at the next round (STO-3.7).
///
/// The [`Follower`](crate::follow::Follower) of a server follows this view of its store.
pub struct SealedView<'a> {
    /// The store.
    inner: &'a dyn ObjectStore,
    /// The keys of `keys.sessions` (SGN-4.12).
    keys: &'a SessionKeys,
    /// The randomness port, for the nonces (SGN-1.6).
    randomness: &'a dyn Randomness,
    /// The last step sealed.
    last_sealed: Mutex<Option<Sealed>>,
}

impl<'a> SealedView<'a> {
    /// The view of `inner` through `keys`, with nonces from `randomness`.
    #[must_use]
    pub const fn new(
        inner: &'a dyn ObjectStore,
        keys: &'a SessionKeys,
        randomness: &'a dyn Randomness,
    ) -> Self {
        Self {
            inner,
            keys,
            randomness,
            last_sealed: Mutex::new(None),
        }
    }

    /// The object of `plaintext` sealed as step `number` of `sequence`, named `name`: the one
    /// sealed before when it is the same name and plaintext.
    fn sealed(
        &self,
        name: &ObjectName,
        sequence: &SequenceName,
        number: StepNumber,
        plaintext: Vec<u8>,
    ) -> Result<Vec<u8>, Failure> {
        let mut last = self.last_sealed.lock().map_err(|_| Failure::internal())?;
        if let Some(sealed) = last.as_ref()
            && sealed.name == name.as_str()
            && sealed.plaintext == plaintext
        {
            return Ok(sealed.object.clone());
        }
        let object = seal_step(self.keys, self.randomness, sequence, number, &plaintext)?;
        *last = Some(Sealed {
            name: name.as_str().to_owned(),
            plaintext,
            object: object.clone(),
        });
        Ok(object)
    }

    /// The plaintext of step `number` of `sequence`, the object `name`.
    async fn opened(
        &self,
        name: &ObjectName,
        sequence: &SequenceName,
        number: StepNumber,
    ) -> Result<ReadOutcome, Failure> {
        match self.inner.read(name, LONGEST_SEALED_STEP).await? {
            ReadOutcome::Absent => Ok(ReadOutcome::Absent),
            ReadOutcome::Found(object) => open_step(self.keys, sequence, number, &object)
                .map(ReadOutcome::Found)
                .map_err(|_| Failure::new(ErrorCode::STO_CORRUPT)),
        }
    }
}

impl ObjectStore for SealedView<'_> {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            match sealed_step_of(name) {
                Some((sequence, number)) => {
                    let object = self.sealed(name, &sequence, number, body)?;
                    self.inner.create(name, object).await
                }
                None => self.inner.create(name, body).await,
            }
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, maximum: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            match sealed_step_of(name) {
                Some((sequence, number)) => self.opened(name, &sequence, number).await,
                None => self.inner.read(name, maximum).await,
            }
        })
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

/// The sealed sequence and the number of the step `name` names, or `None` when it names no step
/// of a sealed sequence. The sequence of a step is its name without its last two segments
/// (STO-3.5).
fn sealed_step_of(name: &ObjectName) -> Option<(SequenceName, StepNumber)> {
    let (rest, _) = name.as_str().rsplit_once('/')?;
    let (sequence, _) = rest.rsplit_once('/')?;
    let sequence = SequenceName::new(sequence).ok()?;
    let number = sequence.step_number_of(name)?;
    is_sealed(&sequence).then_some((sequence, number))
}
