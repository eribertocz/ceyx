//! What the names of the activity log say of its days and chains, and what each digest holds:
//! the days to verify, the digest each must have, and the object each problem names
//! (ADM-7.15, STO-8.4).

use std::collections::{BTreeMap, BTreeSet};

use ceyx_contracts::error::Failure;
use ceyx_storage::sequence::{SequenceName, StepNumber};
use ceyx_storage::store::{ObjectName, ObjectStore};

use super::records::{LogStep, read_digest};
use crate::arguments::AskedDays;
use crate::calendar::Day;

/// The prefix of the names of the activity log (STO-2.3).
const ACTIVITY: &str = "activity/";

/// The sequence of the digests (STO-8.4).
const DIGESTS: &str = "activity/digests";

/// The last part of the name of a joined day (CON-57.1).
const JOINED: &str = "/joined";

/// A digest read back.
struct Digest {
    /// The day it closes.
    day: Day,
    /// The checksum of the step before it, that it names.
    previous: Option<String>,
    /// The checksum of its step.
    checksum: String,
}

/// The days to verify, both included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Range {
    /// The first day.
    pub(super) first: Day,
    /// The last day.
    pub(super) last: Day,
}

/// The names of the activity log.
pub(super) struct Listing {
    /// The sequence of the digests.
    digests_sequence: SequenceName,
    /// The digests listed, by the number of their step; `None` for one that is damaged.
    digests: BTreeMap<StepNumber, Option<Digest>>,
    /// The sequences of each day, chains and joined day, with the numbers of their steps.
    days: BTreeMap<Day, BTreeMap<SequenceName, BTreeSet<StepNumber>>>,
}

impl Listing {
    /// Lists the log of `store` and reads its digests.
    ///
    /// # Errors
    ///
    /// The failure of the store, other than a damaged step.
    pub(super) async fn read(store: &dyn ObjectStore) -> Result<Self, Failure> {
        let mut listing = Self {
            digests_sequence: SequenceName::new(DIGESTS)?,
            digests: BTreeMap::new(),
            days: BTreeMap::new(),
        };
        for name in store.list(ACTIVITY).await? {
            if let Some(number) = listing.digests_sequence.step_number_of(&name) {
                let digest = digest_of(store, &listing.digests_sequence, number).await?;
                listing.digests.insert(number, digest);
            } else if let Some((day, sequence, number)) = step_of_day(&name) {
                let sequences = listing.days.entry(day).or_default();
                sequences.entry(sequence).or_default().insert(number);
            }
        }
        Ok(listing)
    }

    /// The days `asked` of the log (ADM-7.15): from the first day with a digest to the last day
    /// closed, both included, or `None` when no day is. The first is the day of step 1 of the
    /// digests, also when that step is gone; a day before it is of no log. The last closed day
    /// is the last with a digest or with a joined day, which the day close writes before it.
    pub(super) fn range(&self, asked: AskedDays) -> Option<Range> {
        let start = self.day_of_step_one()?;
        let joined = self.days.iter().rev().find(|(_, sequences)| {
            sequences
                .keys()
                .any(|sequence| sequence.as_str().ends_with(JOINED))
        });
        let last_step = self.digests.keys().next_back();
        let closed = last_step
            .and_then(|number| i64::try_from(number.get()).ok())
            .map(|number| start.plus(number - 1))
            .into_iter()
            .chain(joined.map(|(day, _)| *day))
            .max()?;
        let range = Range {
            first: asked.from.map_or(start, |from| from.max(start)),
            last: asked.to.map_or(closed, |to| to.min(closed)),
        };
        (range.first <= range.last).then_some(range)
    }

    /// The day step 1 of the digests closes, by the first digest that can be read; without
    /// one, the first day joined.
    fn day_of_step_one(&self) -> Option<Day> {
        let read = self
            .digests
            .iter()
            .find_map(|(number, digest)| digest.as_ref().map(|digest| (number, digest)));
        if let Some((number, digest)) = read {
            let before = i64::try_from(number.get()).ok()? - 1;
            return Some(digest.day.plus(-before));
        }
        self.days.keys().next().copied()
    }

    /// The number of the step of the digests expected for `day`: each day closed is one step
    /// after the day before it (STO-8.4).
    fn number_of(&self, day: Day) -> Option<StepNumber> {
        let days = day.since(self.day_of_step_one()?);
        StepNumber::new(u64::try_from(days).ok()? + 1)
    }

    /// The object of the step of the digests expected for `day`.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] for a day of no log, or a name that is not one.
    pub(super) fn digest_object(&self, day: Day) -> Result<ObjectName, Failure> {
        let number = self.number_of(day).ok_or_else(Failure::internal)?;
        self.digests_sequence.step_object(number)
    }

    /// The days of `range` without their step in the digests, or whose digest does not name
    /// the step before it.
    pub(super) fn broken_days(&self, range: Range) -> Vec<Day> {
        (0..=range.last.since(range.first))
            .map(|days| range.first.plus(days))
            .filter(|day| !self.has_its_digest(*day))
            .collect()
    }

    /// Whether `day` has its step in the digests, and that step names the one before it.
    fn has_its_digest(&self, day: Day) -> bool {
        let Some(number) = self.number_of(day) else {
            return false;
        };
        let digest_at = |number: StepNumber| self.digests.get(&number).and_then(Option::as_ref);
        let Some(digest) = digest_at(number) else {
            return false;
        };
        let before = match number.previous() {
            None => None,
            Some(before) => match digest_at(before) {
                Some(before) => Some(&before.checksum),
                None => return false,
            },
        };
        digest.day == day && digest.previous.as_ref() == before
    }

    /// The chains of the days of `range`, each with the numbers of its steps; the joined
    /// days are not chains.
    pub(super) fn chains(
        &self,
        range: Range,
    ) -> impl Iterator<Item = (&SequenceName, &BTreeSet<StepNumber>)> {
        self.days
            .range(range.first..)
            .take_while(move |(day, _)| **day <= range.last)
            .flat_map(|(_, sequences)| {
                sequences
                    .iter()
                    .filter(|(sequence, _)| !sequence.as_str().ends_with(JOINED))
            })
    }

    /// The objects of the digests that are damaged.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] for a name that is not one, which its form excludes.
    pub(super) fn damaged_digests(&self) -> Result<BTreeSet<ObjectName>, Failure> {
        self.digests
            .iter()
            .filter(|(_, digest)| digest.is_none())
            .map(|(number, _)| self.digests_sequence.step_object(*number))
            .collect()
    }
}

/// The digest of step `number` of `sequence`, or `None` when it is damaged or gone.
///
/// # Errors
///
/// The failure of the store, other than a damaged step.
async fn digest_of(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
    number: StepNumber,
) -> Result<Option<Digest>, Failure> {
    let LogStep::Found((record, checksum)) = read_digest(store, sequence, number).await? else {
        return Ok(None);
    };
    let day = record
        .object
        .as_ref()
        .and_then(|object| object.id.as_deref())
        .and_then(|id| Day::parse(id.strip_prefix(ACTIVITY)?.strip_suffix(JOINED)?));
    Ok(day.map(|day| Digest {
        day,
        previous: record.previous.map(|previous| previous.as_str().to_owned()),
        checksum,
    }))
}

/// The day, the sequence and the number of the step object `name` of a day, or `None`.
fn step_of_day(name: &ObjectName) -> Option<(Day, SequenceName, StepNumber)> {
    let mut parts = name.as_str().rsplitn(3, '/');
    let _number = parts.next()?;
    let _block = parts.next()?;
    let sequence = SequenceName::new(parts.next()?).ok()?;
    let day = Day::parse(
        sequence
            .as_str()
            .strip_prefix(ACTIVITY)?
            .split('/')
            .next()?,
    )?;
    let number = sequence.step_number_of(name)?;
    Some((day, sequence, number))
}
