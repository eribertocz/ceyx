//! A page of the activity log, newest first, with the filters of `GET /activity` (CON-15.5,
//! CON-15.14, CON-15.15, STO-8.2).

use std::collections::BTreeSet;

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, canonical_bytes,
    read_document,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    ActivityDayRecordsItemDelivered, ActivityJoinedDocument, ActivityRecordAct,
    ActivityRecordActedOnKind, ActivityRecordDocument, ActivityRecordPersonIdentity, Instant, Uuid,
    read_activity_day, read_activity_joined,
};
use ceyx_storage::sequence::{ContentName, StepNumber, StepRead, read_content, read_step};
use ceyx_storage::store::{ObjectStore, ReadOutcome};
use ceyx_text::normalization::is_nfc;

use super::outcome::{Delivered, delivered};
use crate::chain::failures::corrupt;
use crate::chain::records::Day;
use crate::day::{chains_of, is_whole_joined, joined_sequence};

/// The most records of a page (CON-15.14).
pub const MOST_PER_PAGE: usize = 200;

/// The most bytes of a part of a joined day: 20 MB (CON-58.4).
const MOST_PART_BYTES: u64 = 20_000_000;

/// The greatest depth of a part (CON-58.4).
const DEEPEST_PART: u32 = 32;

/// The most bytes of a joined day: 1 MB (CON-57.3).
const MOST_JOINED_BYTES: u64 = 1_000_000;

/// The greatest depth of a joined day (CON-57.3).
const DEEPEST_JOINED: u32 = 3;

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
/// first (CON-15.5): each joined day read from its joined day (STO-8.2), each other day from its
/// chains, with the outcome each record delivers (CON-15.4).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step, a joined day or a part is damaged; [`Failure::internal`] for
/// a `limit` outside 1 to 200; the failure of the store.
pub async fn read_page(
    store: &dyn ObjectStore,
    filters: &Filters,
    limit: usize,
) -> Result<Page, Failure> {
    if !(1..=MOST_PER_PAGE).contains(&limit) {
        return Err(Failure::internal());
    }
    let mut records: Vec<ReadRecord> = Vec::new();
    let mut full = false;
    for day in days_of(store).await?.into_iter().rev() {
        if !day_may_hold(&day, filters) {
            continue;
        }
        records.extend(
            records_of_day(store, &day)
                .await?
                .into_iter()
                .filter(|record| selects(filters, record)),
        );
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
    Ok(Page { records, next })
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

/// Whether `filters` select `record`, its outcome already delivered.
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
    let outcome = filters
        .outcome
        .is_none_or(|outcome| record.outcome == outcome.outcome());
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

/// Every day the log holds a chain or a joined day of, in order: one list of `activity/`.
async fn days_of(store: &dyn ObjectStore) -> Result<Vec<Day>, Failure> {
    let names = store.list("activity/").await?;
    let days: BTreeSet<Day> = names
        .iter()
        .filter_map(|name| {
            let rest = name.as_str().strip_prefix("activity/")?;
            let (day, _) = rest.split_once('/')?;
            Day::parse(day)
        })
        .collect();
    Ok(days.into_iter().collect())
}

/// The records of `day`, each with the outcome it delivers: from its joined day when it has
/// one, from its chains otherwise.
async fn records_of_day(store: &dyn ObjectStore, day: &Day) -> Result<Vec<ReadRecord>, Failure> {
    if let Some(joined) = joined_of(store, day).await? {
        return records_of_joined(store, &joined).await;
    }
    let mut records = Vec::new();
    for chain in chains_of(store, day).await? {
        for mut record in chain.records {
            record.outcome = delivered(store, &record).await?.outcome();
            records.push(record);
        }
    }
    Ok(records)
}

/// The joined day of `day`, when its step exists.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it is damaged (CON-57.3); the failure of the store.
async fn joined_of(
    store: &dyn ObjectStore,
    day: &Day,
) -> Result<Option<ActivityJoinedDocument>, Failure> {
    let StepRead::Found(step) = read_step(store, &joined_sequence(day)?, StepNumber::FIRST).await?
    else {
        return Ok(None);
    };
    let body = step.document().body.as_ref().ok_or_else(corrupt)?;
    let read = strict(
        &canonical_bytes(&body.as_read),
        ContractName::ActivityJoined,
        MOST_JOINED_BYTES,
        DEEPEST_JOINED,
    )?;
    let joined = read_activity_joined(&read).map_err(|_| corrupt())?;
    if !is_whole_joined(&joined, day) {
        return Err(corrupt());
    }
    Ok(Some(joined))
}

/// The records of every part of `joined`, each with the outcome it delivers (CON-58.3).
async fn records_of_joined(
    store: &dyn ObjectStore,
    joined: &ActivityJoinedDocument,
) -> Result<Vec<ReadRecord>, Failure> {
    let mut records = Vec::new();
    for part in &joined.parts {
        let digest = digest_of(&part.sha256).ok_or_else(corrupt)?;
        let generation = u32::try_from(part.generation.get()).map_err(|_| corrupt())?;
        let name = ContentName::new(digest, generation)?;
        let ReadOutcome::Found(bytes) = read_content(store, &name, MOST_PART_BYTES).await? else {
            return Err(corrupt());
        };
        let read = strict(
            &bytes,
            ContractName::ActivityDay,
            MOST_PART_BYTES,
            DEEPEST_PART,
        )?;
        let day = read_activity_day(&read).map_err(|_| corrupt())?;
        for item in day.records {
            let mut record = *item.record;
            if let Some(outcome) = item.delivered {
                record.outcome = match outcome {
                    ActivityDayRecordsItemDelivered::Done => Delivered::Done.outcome(),
                    ActivityDayRecordsItemDelivered::NotDone => Delivered::NotDone.outcome(),
                };
            }
            records.push(record);
        }
    }
    Ok(records)
}

/// `bytes` read strictly as `contract` of version `1.0.0` within `bytes_at_most` and `depth`.
fn strict(
    bytes: &[u8],
    contract: ContractName,
    bytes_at_most: u64,
    depth: u32,
) -> Result<ceyx_contracts::document::ReadDocument, Failure> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(bytes_at_most).ok_or_else(Failure::internal)?,
        depth: MaxDepth::new(depth).ok_or_else(Failure::internal)?,
    };
    let versions = [ContractVersion::parse("1.0.0").ok_or_else(Failure::internal)?];
    read_document(bytes, contract, &versions, limits, &is_nfc).map_err(|_| corrupt())
}

/// The 32 bytes of 64 lowercase hexadecimal digits, or `None`.
fn digest_of(text: &str) -> Option<[u8; 32]> {
    let digits = text.as_bytes();
    if digits.len() != 64 {
        return None;
    }
    let mut digest = [0_u8; 32];
    for (place, pair) in digits.chunks(2).enumerate() {
        let high = char::from(*pair.first()?).to_digit(16)?;
        let low = char::from(*pair.get(1)?).to_digit(16)?;
        if pair.iter().any(u8::is_ascii_uppercase) {
            return None;
        }
        *digest.get_mut(place)? = u8::try_from(high * 16 + low).ok()?;
    }
    Some(digest)
}
