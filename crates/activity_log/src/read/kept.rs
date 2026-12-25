//! What a reader of the log keeps of the steps and the contents it read, which never change
//! (STO-1.2), so that no page reads them again: the records of the steps of the chains and of
//! the parts of the joined days, the joined days, and what the steps of the items say of the
//! acts; and the days of the log. Each is kept within a bound, and read again when it is not kept.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{ActivityJoinedDocument, ActivityRecordDocument};
use ceyx_storage::sequence::{SequenceName, StepNumber};

use super::days::KnownDays;
use super::item_step::ItemStep;
use crate::chain::records::Day;

/// The most records kept, of the newest days.
const MOST_RECORDS: usize = 20_000;

/// The most steps of items kept: over it, those kept are let go and read again when needed.
const MOST_ITEM_STEPS: usize = 50_000;

/// The records of one step of a chain or of one part of a joined day.
pub(super) type Records = Arc<Vec<ActivityRecordDocument>>;

/// Where the records of a step or of a part are kept: the day, the chain (empty for the parts of
/// the joined day) and the number.
pub(super) type RecordsPlace = (Day, String, u64);

/// What a [`KeptSteps`] holds.
#[derive(Default)]
struct Held {
    /// The days of the log.
    days: KnownDays,
    /// The records, by their place.
    records: BTreeMap<RecordsPlace, Records>,
    /// How many records they are in all.
    count: usize,
    /// The joined days.
    joined: BTreeMap<Day, Arc<ActivityJoinedDocument>>,
    /// The steps of the items, by sequence and number.
    items: BTreeMap<SequenceName, BTreeMap<StepNumber, ItemStep>>,
    /// How many steps of items they are in all.
    item_steps: usize,
}

/// The steps a reader of the log read, kept from one page to the next (CON-15.5): empty at
/// first, and shared by every request that reads the log. It holds nothing a page does not read
/// again from storage without it.
#[derive(Default)]
pub struct KeptSteps(Mutex<Held>);

impl KeptSteps {
    /// What is kept, locked.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock is broken.
    fn lock(&self) -> Result<MutexGuard<'_, Held>, Failure> {
        self.0.lock().map_err(|_| Failure::internal())
    }

    /// The days known.
    pub(super) fn days(&self) -> Result<KnownDays, Failure> {
        Ok(self.lock()?.days.clone())
    }

    /// Keeps `days` as the days known.
    pub(super) fn keep_days(&self, days: KnownDays) -> Result<(), Failure> {
        self.lock()?.days = days;
        Ok(())
    }

    /// Lets go what is kept of `day`, which cleaning removed.
    pub(super) fn forget(&self, day: &Day) -> Result<(), Failure> {
        let mut held = self.lock()?;
        held.joined.remove(day);
        held.records.retain(|place, _| place.0 != *day);
        held.count = held.records.values().map(|records| records.len()).sum();
        Ok(())
    }

    /// The records kept at `place`.
    pub(super) fn records(&self, place: &RecordsPlace) -> Result<Option<Records>, Failure> {
        Ok(self.lock()?.records.get(place).cloned())
    }

    /// Keeps `records`, read at `place`: in the room of those of days before, when there is none
    /// left.
    pub(super) fn keep_records(
        &self,
        place: RecordsPlace,
        records: &Records,
    ) -> Result<(), Failure> {
        let mut held = self.lock()?;
        while held.count + records.len() > MOST_RECORDS {
            match held.records.first_key_value() {
                Some((oldest, _)) if oldest.0 < place.0 => {
                    let dropped = held.records.pop_first();
                    held.count -= dropped.map_or(0, |(_, records)| records.len());
                }
                _ => return Ok(()),
            }
        }
        if held.records.insert(place, Arc::clone(records)).is_none() {
            held.count += records.len();
        }
        Ok(())
    }

    /// The joined day kept of `day`.
    pub(super) fn joined(&self, day: &Day) -> Result<Option<Arc<ActivityJoinedDocument>>, Failure> {
        Ok(self.lock()?.joined.get(day).cloned())
    }

    /// Keeps `joined`, the joined day of `day`, instead of the chains of that day, which are not
    /// read once it is joined.
    pub(super) fn keep_joined(
        &self,
        day: &Day,
        joined: &Arc<ActivityJoinedDocument>,
    ) -> Result<(), Failure> {
        let mut held = self.lock()?;
        held.joined.insert(day.clone(), Arc::clone(joined));
        let is_of_a_chain = |place: &RecordsPlace| place.0 == *day && !place.1.is_empty();
        held.records.retain(|place, _| !is_of_a_chain(place));
        held.count = held.records.values().map(|records| records.len()).sum();
        Ok(())
    }

    /// The step `number` kept of the item whose sequence is `sequence`.
    pub(super) fn item_step(
        &self,
        sequence: &SequenceName,
        number: StepNumber,
    ) -> Result<Option<ItemStep>, Failure> {
        let held = self.lock()?;
        Ok(held
            .items
            .get(sequence)
            .and_then(|steps| steps.get(&number))
            .cloned())
    }

    /// The highest number of a step kept of `sequence`.
    pub(super) fn last_item_step(
        &self,
        sequence: &SequenceName,
    ) -> Result<Option<StepNumber>, Failure> {
        let held = self.lock()?;
        Ok(held
            .items
            .get(sequence)
            .and_then(|steps| steps.last_key_value())
            .map(|(number, _)| *number))
    }

    /// Keeps `step`, the step `number` of `sequence`.
    pub(super) fn keep_item_step(
        &self,
        sequence: &SequenceName,
        number: StepNumber,
        step: ItemStep,
    ) -> Result<(), Failure> {
        let mut held = self.lock()?;
        if held.item_steps >= MOST_ITEM_STEPS {
            held.items.clear();
            held.item_steps = 0;
        }
        let steps = held.items.entry(sequence.clone()).or_default();
        if steps.insert(number, step).is_none() {
            held.item_steps += 1;
        }
        Ok(())
    }
}
