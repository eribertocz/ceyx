//! The store of the server, noting the damage its reads find (STO-3.1, CON-67.5): a content
//! object that is not the bytes of its name and a step that fails its strict reading, held in
//! memory for Health. The read answers what the store answered; whoever asked refuses it.
//! Sealed steps are not looked at: one that does not open ends its session, and is no damage of
//! storage by itself (STO-7.6). Nothing here logs a name or a byte.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use ceyx_clock_and_randomness::Clock;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::Instant;
use ceyx_crypto::sha256;
use ceyx_storage::sequence::{SequenceName, read_step};
use ceyx_storage::session::is_sealed;
use ceyx_storage::store::{
    CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture, StoreTelemetry,
};
use ceyx_web_door::admin::DamageFound;

/// The prefix of the name of a content object (STO-2.3).
const CONTENT_PREFIX: &str = "content/";

/// The most damage held: what Health shows (CON-67.5).
const MOST_DAMAGE: usize = 100;

/// The store of the server, and the damage its reads found since it started.
pub(crate) struct WatchedStore {
    /// The store.
    inner: &'static dyn ObjectStore,
    /// The clock port.
    clock: &'static dyn Clock,
    /// When each damaged sequence or content object was first found, by its name.
    found: Mutex<BTreeMap<String, Instant>>,
}

impl WatchedStore {
    /// `inner`, whose damage is noted at the instants of `clock`.
    pub(crate) const fn new(inner: &'static dyn ObjectStore, clock: &'static dyn Clock) -> Self {
        Self {
            inner,
            clock,
            found: Mutex::new(BTreeMap::new()),
        }
    }

    /// The damage found since the start (CON-67.5).
    pub(crate) fn damage(&self) -> Vec<DamageFound> {
        self.found
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .map(|(sequence, found_at)| DamageFound {
                found_at: found_at.clone(),
                sequence: sequence.clone(),
                finding: ErrorCode::STO_CORRUPT.as_str().to_owned(),
            })
            .collect()
    }

    /// Notes damage in `name` now, unless it is held already; the oldest gives its place.
    fn note(&self, name: String) {
        let now = self.clock.wall_time().rfc3339();
        let Some(now) = now.and_then(|text| Instant::parse(&text)) else {
            return;
        };
        let mut found = self.found.lock().unwrap_or_else(PoisonError::into_inner);
        found.entry(name).or_insert(now);
        if found.len() > MOST_DAMAGE {
            let oldest = found
                .iter()
                .min_by(|left, right| left.1.as_str().cmp(right.1.as_str()))
                .map(|(name, _)| name.clone());
            if let Some(oldest) = oldest {
                found.remove(&oldest);
            }
        }
    }
}

impl ObjectStore for WatchedStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        self.inner.create(name, body)
    }

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            let read = self.inner.read(name, maximum_bytes).await?;
            if let ReadOutcome::Found(bytes) = &read
                && let Some(damaged) = damaged_name(name, bytes).await
            {
                self.note(damaged);
            }
            Ok(read)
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

/// The name damage in the object `name` is told by, when `bytes` are not whole: the content
/// object itself, or the sequence of a step; `None` when they are whole or no such object.
async fn damaged_name(name: &ObjectName, bytes: &[u8]) -> Option<String> {
    let text = name.as_str();
    if let Some(rest) = text.strip_prefix(CONTENT_PREFIX) {
        let digits = rest.split('/').next()?;
        return (hexadecimal(&sha256(bytes)) != digits).then(|| text.to_owned());
    }
    let sequence = sequence_of_step(name)?;
    let number = sequence.step_number_of(name)?;
    if is_sealed(&sequence) {
        return None;
    }
    read_step(&OneObject(bytes), &sequence, number)
        .await
        .is_err()
        .then(|| sequence.as_str().to_owned())
}

/// The sequence of the step the object `name` holds: its name without its block and its number
/// (STO-3.5), or `None` when it is too short to be one.
pub(crate) fn sequence_of_step(name: &ObjectName) -> Option<SequenceName> {
    let sequence = name.as_str().rsplitn(3, '/').nth(2)?;
    SequenceName::new(sequence).ok()
}

/// The lowercase hexadecimal digits of `bytes`.
pub(crate) fn hexadecimal(bytes: &[u8]) -> String {
    bytes
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 0x0f])
        .filter_map(|digit| char::from_digit(u32::from(digit), 16))
        .collect()
}

/// Bytes already read, given to the reader of steps as the object it asks for.
struct OneObject<'a>(&'a [u8]);

impl ObjectStore for OneObject<'_> {
    fn create<'a>(&'a self, _: &'a ObjectName, _: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async { Err(Failure::internal()) })
    }

    fn read<'a>(&'a self, _: &'a ObjectName, _: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async { Ok(ReadOutcome::Found(self.0.to_vec())) })
    }

    fn list<'a>(&'a self, _: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async { Err(Failure::internal()) })
    }

    fn delete<'a>(&'a self, _: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async { Err(Failure::internal()) })
    }
}
