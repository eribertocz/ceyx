//! A page of the activity log, newest first, with the filters of `GET /activity` (CON-15.5,
//! CON-15.14, CON-15.15, STO-8.2).

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordActedOnKind, ActivityRecordDocument, ActivityRecordOutcome,
    ActivityRecordPersonIdentity, Instant, Uuid,
};
use ceyx_storage::store::ObjectStore;

use super::day::{joined_of, records_of_chains, records_of_part};
use super::days::{ListedChains, days_of};
use super::kept::{KeptSteps, Records};
use super::outcome::{Delivered, outcomes};
use crate::chain::records::Day;

/// The most records of a page (CON-15.14).
pub const MOST_PER_PAGE: usize = 200;

/// The instant a page read with nothing kept gives: it lists the whole log, whatever the clock.
const START: WallTime = WallTime::from_unix_nanoseconds(0);

/// Where a page starts: after this record, in the order of the log, newest first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Position {
    /// The `at` of the last record given.
    pub at: Instant,
    /// Its `record_id`.
    pub record_id: Uuid,
}

/// The filters of a read (CON-15.15), each optional.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filters {
    /// Only the records whose actor is this person.
    pub person: Option<ActivityRecordPersonIdentity>,
    /// Only the records on this object: its kind and its identifier, or the person's
    /// `<issuer> <subject>` for kind `person`.
    pub object: Option<(ActivityRecordActedOnKind, String)>,
    /// Only the records of this act.
    pub act: Option<ActivityRecordAct>,
    /// Only the records that deliver this outcome.
    pub outcome: Option<Delivered>,
    /// Only the records at or after this instant.
    pub from: Option<Instant>,
    /// Only the records before this instant.
    pub to: Option<Instant>,
    /// Only the records after this one, newest first.
    pub after: Option<Position>,
}

/// A record as a reader receives it: whole, its outcome the one it delivers (CON-15.4).
pub type ReadRecord = ActivityRecordDocument;

/// A page of the log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// Its records, newest first: by `at`, then by `record_id`, each in reverse byte order.
    pub records: Vec<ReadRecord>,
    /// Where the next page starts, when there are more records.
    pub next: Option<Position>,
}

/// The page of at most `limit` records (1 to 200, CON-15.14) that `filters` select, newest
/// first (CON-15.5), as [`read_page_keeping`] reads it with nothing kept before.
///
/// # Errors
///
/// As [`read_page_keeping`].
pub async fn read_page(
    store: &dyn ObjectStore,
    filters: &Filters,
    limit: usize,
) -> Result<Page, Failure> {
    read_page_keeping(store, &KeptSteps::default(), START, filters, limit).await
}

/// The page of at most `limit` records (1 to 200, CON-15.14) that `filters` select, newest
/// first (CON-15.5): each joined day read from its joined day (STO-8.2), each other day from its
/// chains, with the outcome each record delivers (CON-15.4). The page is chosen first, and only
/// the outcomes of its records are derived, unless `filters` ask for an outcome. The steps read
/// are held in `kept`, and those it holds are not read again; nor are the days it knows to be
/// joined listed again, `now` being the instant of the clock port.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step, a joined day or a part is damaged; [`Failure::internal`] for
/// a `limit` outside 1 to 200; the failure of the store.
pub async fn read_page_keeping(
    store: &dyn ObjectStore,
    kept: &KeptSteps,
    now: WallTime,
    filters: &Filters,
    limit: usize,
) -> Result<Page, Failure> {
    if !(1..=MOST_PER_PAGE).contains(&limit) {
        return Err(Failure::internal());
    }
    let reading = Reading {
        store,
        kept,
        filters,
        most: limit + 1,
    };
    let mut records: Vec<ReadRecord> = Vec::new();
    let mut full = false;
    for (day, chains) in days_of(store, kept, now).await?.into_iter().rev() {
        if !day_may_hold(&day, filters) {
            continue;
        }
        records.extend(reading.newest_of_day(&day, &chains).await?);
        if full {
            break;
        }
        full = records.len() > limit;
    }
    records.sort_by(|first, second| log_order(second, first));
    let next = (records.len() > limit).then(|| {
        let last = &records[limit - 1];
        Position {
            at: last.at.clone(),
            record_id: last.record_id.clone(),
        }
    });
    records.truncate(limit);
    reading.deliver(&mut records).await?;
    Ok(Page { records, next })
}

/// What reading a page needs.
struct Reading<'a> {
    /// The store.
    store: &'a dyn ObjectStore,
    /// The steps kept.
    kept: &'a KeptSteps,
    /// The filters of the page.
    filters: &'a Filters,
    /// The most records of one day the page may need: those of the page and one more, which
    /// says that there is a next page.
    most: usize,
}

impl Reading<'_> {
    /// The newest records of `day` that the filters select, at most `most`, in any order. The
    /// parts of a joined day, which are in the order of the log (CON-58.1), are read from the
    /// last one, until there are enough records or a part starts before `from`: the parts before
    /// it are older still.
    async fn newest_of_day(
        &self,
        day: &Day,
        chains: &ListedChains,
    ) -> Result<Vec<ReadRecord>, Failure> {
        let Some(joined) = joined_of(self.store, self.kept, day).await? else {
            let groups = records_of_chains(self.store, self.kept, day, chains).await?;
            return self.newest(&groups, self.most).await;
        };
        let mut records = Vec::new();
        for part in joined.parts.iter().enumerate().rev() {
            let Some(group) = records_of_part(self.store, self.kept, day, part).await? else {
                return Ok(Vec::new());
            };
            let missing = self.most - records.len();
            let some = self.newest(std::slice::from_ref(&group), missing).await?;
            records.extend(some);
            let is_last_needed = group.first().is_some_and(|record| {
                let from = self.filters.from.as_ref();
                from.is_some_and(|from| instant_order(&record.at) < instant_order(from))
            });
            if records.len() == self.most || is_last_needed {
                break;
            }
        }
        Ok(records)
    }

    /// The newest records of `groups` that the filters select, at most `most`. When they ask for
    /// an outcome, the outcomes are derived from the newest record on, until there are enough.
    async fn newest(&self, groups: &[Records], most: usize) -> Result<Vec<ReadRecord>, Failure> {
        let mut selected: Vec<&ReadRecord> = groups
            .iter()
            .flat_map(|group| group.iter())
            .filter(|record| selects(self.filters, record))
            .collect();
        if self.filters.outcome.is_none() {
            if selected.len() > most {
                selected.select_nth_unstable_by(most, |first, second| log_order(second, first));
                selected.truncate(most);
            }
            return Ok(selected.into_iter().cloned().collect());
        }
        selected.sort_unstable_by(|first, second| log_order(second, first));
        let mut records = Vec::new();
        for some in selected.chunks(MOST_PER_PAGE) {
            let mut some: Vec<ReadRecord> = some.iter().map(|record| (*record).clone()).collect();
            self.deliver(&mut some).await?;
            some.retain(|record| delivers(self.filters, record));
            records.extend(some);
            if records.len() >= most {
                records.truncate(most);
                break;
            }
        }
        Ok(records)
    }

    /// Gives each of `records` the outcome it delivers (CON-15.4).
    async fn deliver(&self, records: &mut [ReadRecord]) -> Result<(), Failure> {
        let given: Vec<&ReadRecord> = records.iter().collect();
        let outcomes = outcomes(self.store, self.kept, &given).await?;
        for (record, outcome) in records.iter_mut().zip(outcomes) {
            record.outcome = outcome.outcome();
        }
        Ok(())
    }
}

/// The order of the log, oldest first: by `at`, then by `record_id` in byte order.
fn log_order(first: &ReadRecord, second: &ReadRecord) -> std::cmp::Ordering {
    (first.at.as_str(), first.record_id.as_str().as_bytes())
        .cmp(&(second.at.as_str(), second.record_id.as_str().as_bytes()))
}

/// Whether `record` is after `position` in the order of the log, newest first.
fn after_position(position: &Position, record: &ReadRecord) -> bool {
    (
        instant_order(&record.at),
        record.record_id.as_str().as_bytes(),
    ) < (
        instant_order(&position.at),
        position.record_id.as_str().as_bytes(),
    )
}

/// The key that orders `instant` in time: its date and time to the second, then its fraction
/// as 9 digits, so that `05:00:03Z` and `05:00:03.000Z` are the same instant and come before
/// `05:00:03.001Z` (CON-15.15).
fn instant_order(instant: &Instant) -> (&str, [u8; 9]) {
    let text = instant.as_str();
    let seconds = text.get(..19).unwrap_or(text);
    let mut fraction = [b'0'; 9];
    let digits = text
        .get(19..)
        .and_then(|rest| rest.strip_prefix('.'))
        .and_then(|rest| rest.strip_suffix('Z'))
        .unwrap_or_default();
    for (place, digit) in fraction.iter_mut().zip(digits.bytes()) {
        *place = digit;
    }
    (seconds, fraction)
}

/// Whether `record`, its outcome delivered, has the outcome `filters` ask for.
fn delivers(filters: &Filters, record: &ReadRecord) -> bool {
    filters
        .outcome
        .is_none_or(|outcome| record.outcome == outcome.outcome())
}

/// Whether `filters` select `record`, its outcome delivered or not: a stored outcome that is
/// not `attempted` is the one it delivers.
fn selects(filters: &Filters, record: &ReadRecord) -> bool {
    let person = filters
        .person
        .as_ref()
        .is_none_or(|person| record.actor.person.as_ref() == Some(person));
    let object = filters.object.as_ref().is_none_or(|(kind, id)| {
        record.object.as_ref().is_some_and(|object| {
            object.kind == *kind
                && match &object.person {
                    Some(person) => format!("{} {}", person.issuer, person.subject) == *id,
                    None => object.id.as_deref() == Some(id.as_str()),
                }
        })
    });
    let act = filters.act.is_none_or(|act| record.act == act);
    let outcome = record.outcome == ActivityRecordOutcome::Attempted || delivers(filters, record);
    let from = filters
        .from
        .as_ref()
        .is_none_or(|from| instant_order(&record.at) >= instant_order(from));
    let to = filters
        .to
        .as_ref()
        .is_none_or(|to| instant_order(&record.at) < instant_order(to));
    let after = filters
        .after
        .as_ref()
        .is_none_or(|position| after_position(position, record));
    person && object && act && outcome && from && to && after
}

/// Whether a record of `day` may pass `to` and `after`. A closing record of a chain may be
/// written on the day after its chain's, so the day after is read too: a page reads one day
/// past the one that fills it.
fn day_may_hold(day: &Day, filters: &Filters) -> bool {
    let day_of = |instant: &Instant| instant.as_str().get(..10).unwrap_or_default().to_owned();
    let before_to = filters
        .to
        .as_ref()
        .is_none_or(|to| day.as_str() <= day_of(to).as_str());
    let before_after = filters
        .after
        .as_ref()
        .is_none_or(|position| day.as_str() <= day_of(&position.at).as_str());
    before_to && before_after
}
