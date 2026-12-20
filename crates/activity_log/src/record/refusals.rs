//! The refusals of the acts of signed-in people (CON-15.9): at most 10 recorded per person per
//! minute, the others of that minute summed into one `refusals_summed`.

use std::collections::BTreeMap;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::ActivityRecordPersonIdentity;

use super::act::Door;

/// The most refusals of one person recorded in one minute (CON-15.9) [Default].
const MOST_PER_MINUTE: u32 = 10;

/// The nanoseconds of a minute.
const MINUTE: i128 = 60_000_000_000;

/// A minute of UTC, counted from 1970-01-01T00:00Z.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Minute(i128);

impl Minute {
    /// The minute of `time`.
    pub(crate) const fn of(time: WallTime) -> Self {
        Self(time.unix_nanoseconds().div_euclid(MINUTE))
    }
}

/// What a refusal becomes (CON-15.9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Noted {
    /// It is recorded on its own, `refused` with its code.
    Recorded,
    /// It is summed into the `refusals_summed` of its minute.
    Summed,
}

/// The refusals summed of one person in one minute, due when that minute has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Summed {
    /// The person.
    pub(crate) person: ActivityRecordPersonIdentity,
    /// The door of the first refusal summed.
    pub(crate) door: Door,
    /// The refusal of the first refusal summed, whose code the sum carries.
    pub(crate) refusal: Failure,
    /// How many were summed.
    pub(crate) count: u64,
}

/// The refusals of one person in the current minute.
struct OfPerson {
    /// The minute.
    minute: Minute,
    /// How many were recorded on their own.
    recorded: u32,
    /// The door and the refusal of the first refusal summed, and how many were summed.
    summed: Option<(Door, Failure, u64)>,
}

/// The refusals of the minute, per person.
#[derive(Default)]
pub(crate) struct Refusals(BTreeMap<(String, String), OfPerson>);

impl Refusals {
    /// Notes the refusal `refusal` of `person` through `door` in `minute`. Takes first the sums
    /// of the minutes before `minute`, which are due.
    pub(crate) fn note(
        &mut self,
        person: &ActivityRecordPersonIdentity,
        door: &Door,
        refusal: Failure,
        minute: Minute,
    ) -> (Noted, Vec<Summed>) {
        let due = self.due(minute);
        let key = (person.issuer.clone(), person.subject.clone());
        let entry = self.0.entry(key).or_insert(OfPerson {
            minute,
            recorded: 0,
            summed: None,
        });
        if entry.recorded < MOST_PER_MINUTE {
            entry.recorded += 1;
            return (Noted::Recorded, due);
        }
        match &mut entry.summed {
            Some((_, _, count)) => *count += 1,
            None => entry.summed = Some((door.clone(), refusal, 1)),
        }
        (Noted::Summed, due)
    }

    /// The sums of the minutes before `minute`, taken out: each is written as one
    /// `refusals_summed` (CON-15.9). The counts of those minutes are forgotten.
    pub(crate) fn due(&mut self, minute: Minute) -> Vec<Summed> {
        let ended: Vec<(String, String)> = self
            .0
            .iter()
            .filter(|(_, of_person)| of_person.minute < minute)
            .map(|(key, _)| key.clone())
            .collect();
        ended
            .into_iter()
            .filter_map(|key| {
                let of_person = self.0.remove(&key)?;
                let (door, refusal, count) = of_person.summed?;
                let (issuer, subject) = key;
                Some(Summed {
                    person: ActivityRecordPersonIdentity { issuer, subject },
                    door,
                    refusal,
                    count,
                })
            })
            .collect()
    }

    /// Every sum, whatever its minute, taken out: when the chain closes.
    pub(crate) fn all(&mut self) -> Vec<Summed> {
        self.due(Minute(i128::MAX))
    }
}
